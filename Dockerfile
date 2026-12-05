FROM node:24-trixie-slim AS node

FROM rust:1.100.1-trixie
ARG TARGETARCH
ARG LARAVEL_CLI_VERSION=0.5.0

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm

RUN set -eux; \
    ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm; \
    ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx; \
    case "$TARGETARCH" in \
        amd64) cli_arch=x86_64 ;; \
        arm64) cli_arch=aarch64 ;; \
        *) echo "Unsupported Laravel CLI architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    cli_archive="laravel-cli-${cli_arch}-unknown-linux-gnu.tar.xz"; \
    cli_release="https://github.com/laravel/cli-releases/releases/download/v${LARAVEL_CLI_VERSION}"; \
    cli_dir="$(mktemp -d)"; \
    cd "$cli_dir"; \
    curl -fsSLO --retry 3 "$cli_release/$cli_archive"; \
    curl -fsSLO --retry 3 "$cli_release/$cli_archive.sha256"; \
    sha256sum -c "$cli_archive.sha256"; \
    tar -xJf "$cli_archive"; \
    install -m 0755 "laravel-cli-${cli_arch}-unknown-linux-gnu/laravel" /usr/local/bin/laravel; \
    cd /; \
    rm -rf "$cli_dir"; \
    laravel --version

RUN useradd --create-home --uid 1000 --user-group dev \
    && install -d -o dev -g dev /app /app/target /home/dev/.cargo /home/dev/.cargo/registry \
    && touch /app/target/.keep /home/dev/.cargo/registry/.keep \
    && chown dev:dev /app/target/.keep /home/dev/.cargo/registry/.keep

ENV HOME=/home/dev CARGO_HOME=/home/dev/.cargo TINI_KILL_PROCESS_GROUP=1
WORKDIR /app
USER dev

COPY --chown=dev:dev package.json package-lock.json ./
RUN --mount=type=cache,id=go-beyond-your-stack-npm,target=/home/dev/.npm,uid=1000,gid=1000 \
    npm ci --prefer-offline --no-audit --no-fund

COPY --chown=dev:dev . .
CMD ["laravel", "dev"]
