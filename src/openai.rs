use laravel::http::client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::time::Duration;

use crate::config::services::OpenAi;

const ENDPOINT: &str = "https://api.openai.com/v1/responses";
const TIMEOUT: Duration = Duration::from_secs(25);

pub(crate) struct OpenAiClient {
    config: OpenAi,
    log_raw_response: bool,
}

#[derive(Serialize)]
pub(crate) struct InputMessage<'a> {
    pub role: &'a str,
    pub content: &'a str,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ResponseError {
    #[error("OpenAI is not configured")]
    NotConfigured,
    #[error("OpenAI request timed out")]
    TimedOut,
    #[error("OpenAI could not be reached")]
    Unavailable,
    #[error("OpenAI returned HTTP {0}")]
    Rejected(u16),
    #[error("OpenAI returned an unusable response: {0}")]
    InvalidReply(&'static str),
    #[error("OpenAI returned an unusable response: invalid {part} at line {line}, column {column}")]
    InvalidJson {
        part: &'static str,
        line: usize,
        column: usize,
    },
}

#[derive(Deserialize)]
struct Response {
    status: String,
    incomplete_details: Option<IncompleteDetails>,
    #[serde(default)]
    output: Vec<OutputItem>,
}

#[derive(Deserialize)]
struct IncompleteDetails {
    reason: String,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum OutputItem {
    #[serde(rename = "message")]
    Message { content: Vec<OutputContent> },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OutputContent {
    OutputText {
        text: String,
    },
    Refusal,
    #[serde(other)]
    Other,
}

impl OpenAiClient {
    pub fn configured() -> Self {
        let config = laravel::config();
        let openai = config.section::<OpenAi>();
        Self {
            config: openai.clone(),
            log_raw_response: config.app.env.is_local() && openai.log_raw_response,
        }
    }

    pub async fn structured<T: DeserializeOwned>(
        &self,
        instructions: &str,
        input: &[InputMessage<'_>],
        schema_name: &str,
        schema: Value,
    ) -> Result<T, ResponseError> {
        let key = self
            .config
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .ok_or(ResponseError::NotConfigured)?;
        let request = client::post(ENDPOINT)
            .token(key)
            .accept_json()
            .configure_transport(|transport| transport.redirect(client::reqwest::redirect::Policy::none()))
            .json(json!({
                "model": self.config.model,
                "store": false,
                "reasoning": {"effort": "low"},
                "max_output_tokens": 4096,
                "instructions": instructions,
                "input": input,
                "text": {"format": {"type": "json_schema", "name": schema_name, "strict": true, "schema": schema}}
            }))
            .send();
        let response = tokio::time::timeout(TIMEOUT, request)
            .await
            .map_err(|_| ResponseError::TimedOut)?
            .map_err(|_| ResponseError::Unavailable)?;
        if self.log_raw_response {
            let body = redact_response(&response.text(), key);
            tracing::info!(schema = schema_name, status = response.status().as_u16(), body = ?body, "OpenAI raw response");
        }
        if !response.successful() {
            return Err(ResponseError::Rejected(response.status().as_u16()));
        }
        let response: Response = decode_json(response.bytes(), "Responses API envelope")?;
        if response.status != "completed" {
            let reason = match response
                .incomplete_details
                .as_ref()
                .map(|details| details.reason.as_str())
            {
                Some("max_output_tokens") => "the response reached its output token limit",
                Some("content_filter") => "the response was stopped by the content filter",
                _ => "the provider did not complete the response",
            };
            return Err(ResponseError::InvalidReply(reason));
        }
        let mut output = String::new();
        for item in response.output {
            if let OutputItem::Message { content } = item {
                for part in content {
                    match part {
                        OutputContent::OutputText { text } => output.push_str(&text),
                        OutputContent::Refusal => {
                            return Err(ResponseError::InvalidReply("the model refused the request"));
                        }
                        OutputContent::Other => {}
                    }
                }
            }
        }
        if output.trim().is_empty() {
            return Err(ResponseError::InvalidReply("the response has no output text"));
        }
        decode_json(output.as_bytes(), "structured output")
    }
}

fn decode_json<T: DeserializeOwned>(body: &[u8], part: &'static str) -> Result<T, ResponseError> {
    serde_json::from_slice(body).map_err(|error| ResponseError::InvalidJson {
        part,
        line: error.line(),
        column: error.column(),
    })
}

fn redact_response(body: &str, key: &str) -> String {
    let mut body = body.replace(key, "[redacted]");
    for marker in ["/plans/view#", "Bearer ", "sk-"] {
        let mut start = 0;
        while let Some(offset) = body[start..].find(marker) {
            let marker_start = start + offset;
            let value_start = marker_start + marker.len();
            let value_length = body[value_start..]
                .bytes()
                .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                .count();
            let embedded_key_prefix =
                marker == "sk-" && marker_start > 0 && body.as_bytes()[marker_start - 1].is_ascii_alphanumeric();
            if embedded_key_prefix || value_length == 0 || (marker == "Bearer " && value_length < 14) {
                start = value_start;
                continue;
            }
            let redact_start = if marker == "sk-" { marker_start } else { value_start };
            body.replace_range(redact_start..value_start + value_length, "[redacted]");
            start = redact_start + "[redacted]".len();
        }
    }
    body
}

#[cfg(test)]
mod tests {
    use super::redact_response;

    #[test]
    fn console_body_keeps_the_response_and_masks_credentials() {
        let key = "configured-test-value";
        let body = r#"{"text":"task-based practice","key":"configured-test-value","error":"invalid sk-proj-synthetic","link":"/plans/view#synthetic-plan-token","auth":"Bearer synthetic-bearer-token"}"#;
        let expected = r#"{"text":"task-based practice","key":"[redacted]","error":"invalid [redacted]","link":"/plans/view#[redacted]","auth":"Bearer [redacted]"}"#;
        assert_eq!(redact_response(body, key), expected);
    }
}
