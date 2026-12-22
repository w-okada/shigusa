FROM rust:1.96-slim-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends \
    cmake g++ make nasm python3 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock release.json ./
COPY core/ core/
COPY wasm/ wasm/
COPY server/Cargo.toml server/
COPY server/src/ server/src/
COPY server/static/ server/static/
COPY tools/shigusa-gen/shigusa_gen/prompts.json tools/shigusa-gen/shigusa_gen/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --locked --release -p shigusa && \
    mkdir -p /dist/libjpeg-turbo && cp target/release/shigusa /dist/ && \
    cp "$CARGO_HOME"/registry/src/*/turbojpeg-sys-*/libjpeg-turbo/LICENSE.md \
       "$CARGO_HOME"/registry/src/*/turbojpeg-sys-*/libjpeg-turbo/README.ijg /dist/libjpeg-turbo/

# Use the release manifest so locally generated characters stay out of the image.
FROM builder AS bundle
COPY tools/package_server.py tools/release.py tools/
RUN --mount=type=bind,source=server/assets,target=/src/server/assets \
    PYTHONPATH=tools python3 - <<'PY'
from pathlib import Path
from package_server import ROOT, copy_character_files, load_release

copy_character_files(ROOT, Path("/dist"), load_release()["characters"])
PY

FROM debian:bookworm-slim AS runtime
WORKDIR /app
COPY --from=bundle /dist/ ./
RUN mkdir work && chown 10001:10001 assets work
USER 10001:10001
EXPOSE 8090
ENTRYPOINT ["/app/shigusa"]
CMD ["serve", "--host", "0.0.0.0", "--project-root", "/app"]

# Optional Python worker for character creation and repair.
FROM runtime AS generation
USER root
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates python3 && rm -rf /var/lib/apt/lists/*
COPY --from=ghcr.io/astral-sh/uv:0.13.5 /uv /usr/local/bin/uv
COPY --chown=10001:10001 tools/shigusa-gen/ tools/shigusa-gen/
ENV HOME=/tmp UV_PYTHON_DOWNLOADS=never
USER 10001:10001
RUN uv sync --locked --no-cache --project tools/shigusa-gen
# The server invokes uv run for each job. Reuse the environment built above.
ENV UV_NO_SYNC=1

# Default image for streaming, viewing and ZIP transfers.
FROM runtime AS server
