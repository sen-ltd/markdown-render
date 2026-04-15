# syntax=docker/dockerfile:1.6

# ---------- Builder ----------
FROM rust:1.90-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build

# Cache deps: manifests first.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && \
    echo 'fn main(){}' > src/main.rs && \
    echo '' > src/lib.rs && \
    cargo build --release && \
    rm -rf src

# Real source + tests.
COPY src ./src
COPY tests ./tests

# Touch so cargo rebuilds with real code.
RUN touch src/main.rs src/lib.rs && \
    cargo build --release && \
    cargo test --release

# ---------- Runtime ----------
FROM alpine:3.20

RUN adduser -D -u 1000 mdrender

USER mdrender
WORKDIR /home/mdrender

COPY --from=builder /build/target/release/markdown-render /usr/local/bin/markdown-render

ENV PORT=8000 HOST=0.0.0.0
EXPOSE 8000

ENTRYPOINT ["/usr/local/bin/markdown-render"]
