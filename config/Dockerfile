# syntax=docker/dockerfile:1.7@sha256:a57df69d0ea827fb7266491f2813635de6f17269be881f696fbfdf2d83dda33e

# rust:1.99.1-alpine (Alpine 3.24), pinned to the verified official image index.
FROM rust@sha256:44819b27be4c97b0e4d7203bd2e02c4820f97700211b6a37fb4c246a2de59383 AS builder
WORKDIR /app

# Only build-time dependencies; no compiler or package manager artifacts are
# copied from this stage. Keep the native compiler and Cargo job budget bounded.
RUN apk add --no-cache \
    build-base=0.5-r4 \
    linux-headers=7.0.0-r1 \
    cmake=4.2.3-r0 \
    perl=5.42.3-r0 \
    pkgconf=2.5.1-r0 \
    nasm=3.01-r0
ENV CARGO_BUILD_JOBS=2 CMAKE_BUILD_PARALLEL_LEVEL=2
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
RUN --mount=type=cache,id=rgotify-musl-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=rgotify-musl-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=rgotify-musl-target,target=/app/target,sharing=locked \
    set -eu; \
    cargo build --release --locked --bin rgotify; \
    bin=target/release/rgotify; \
    readelf -l "$bin" > /tmp/rgotify-program-headers; \
    if grep -q INTERP /tmp/rgotify-program-headers; then echo "Unexpected dynamic interpreter" >&2; exit 1; fi; \
    readelf -d "$bin" > /tmp/rgotify-dynamic-section; \
    if grep -q NEEDED /tmp/rgotify-dynamic-section; then echo "Unexpected dynamic library" >&2; exit 1; fi; \
    strip --strip-unneeded "$bin"; \
    install -m 755 "$bin" /usr/local/bin/rgotify

# Compile the tiny packaging-only init/liveness helper with the same pinned
# compiler. The existing versioned application source remains unchanged.
COPY config/container-runtime.rs /tmp/container-runtime.rs
RUN set -eu; \
    rustc --edition=2024 -C opt-level=s -C strip=symbols \
      /tmp/container-runtime.rs -o /usr/local/bin/rgotify-container; \
    readelf -l /usr/local/bin/rgotify-container > /tmp/init-program-headers; \
    if grep -q INTERP /tmp/init-program-headers; then exit 1; fi; \
    readelf -d /usr/local/bin/rgotify-container > /tmp/init-dynamic-section; \
    if grep -q NEEDED /tmp/init-dynamic-section; then exit 1; fi; \
    mkdir -p /runtime/data/logs /runtime/tmp /runtime/etc/ssl/certs /runtime/usr/share/rgotify; \
    chown -R 1000:1000 /runtime/data; chmod 1777 /runtime/tmp; \
    cp /etc/ssl/certs/ca-certificates.crt /runtime/etc/ssl/certs/; \
    test -s /runtime/etc/ssl/certs/ca-certificates.crt; \
    cp Cargo.lock /runtime/usr/share/rgotify/Cargo.lock; \
    printf 'root:x:0:0:root:/root:/sbin/nologin\ngotify:x:1000:1000::/data:/sbin/nologin\n' > /runtime/etc/passwd; \
    printf 'root:x:0:\ngotify:x:1000:\n' > /runtime/etc/group

# No package manager, libc, shell, or OS utilities at runtime. Include the
# locked crate manifest as non-secret audit metadata for image scanners.
FROM scratch
COPY --from=builder /runtime/ /
COPY --from=builder /usr/local/bin/rgotify /usr/local/bin/rgotify
COPY --from=builder /usr/local/bin/rgotify-container /usr/local/bin/rgotify-container
WORKDIR /data
ENV HOME=/data \
    RUNNING_IN_CONTAINER=1 \
    RUST_LOG=info \
    SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt \
    GOTIFY_MCP_HOST=0.0.0.0 \
    GOTIFY_MCP_PORT=40020

LABEL io.modelcontextprotocol.server.name="ai.dinglebear/rgotify"
EXPOSE 40020/tcp
USER 1000:1000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["/usr/local/bin/rgotify-container", "--container-health"]

ENTRYPOINT ["/usr/local/bin/rgotify-container"]
CMD ["serve", "mcp"]
