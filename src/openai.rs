use laravel::http::client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::time::Duration;

use crate::config::services::OpenAi;

const ENDPOINT: &str = "https://api.openai.com/v1/responses";
const TIMEOUT: Duration = Duration::from_secs(25);

pub(crate) struct OpenAiClient {
    config: OpenAi,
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
    #[error("OpenAI returned an unusable response")]
    InvalidReply,
}

#[derive(Deserialize)]
struct Response {
    status: String,
    output: Vec<OutputItem>,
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
        Self {
            config: laravel::config().section::<OpenAi>().clone(),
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
        if !response.successful() {
            return Err(ResponseError::Rejected(response.status().as_u16()));
        }
        let response = response.json::<Response>().map_err(|_| ResponseError::InvalidReply)?;
        if response.status != "completed" {
            return Err(ResponseError::InvalidReply);
        }
        let mut output = String::new();
        for item in response.output {
            if let OutputItem::Message { content } = item {
                for part in content {
                    match part {
                        OutputContent::OutputText { text } => output.push_str(&text),
                        OutputContent::Refusal => return Err(ResponseError::InvalidReply),
                        OutputContent::Other => {}
                    }
                }
            }
        }
        serde_json::from_str(&output).map_err(|_| ResponseError::InvalidReply)
    }
}
