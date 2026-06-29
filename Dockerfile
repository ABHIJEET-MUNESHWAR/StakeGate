# ---- Builder ----
FROM rust:1.89-slim-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin stakegate

# ---- Runtime ----
FROM debian:bookworm-slim AS runtime
RUN set -eux; apt-get update; apt-get install -y --no-install-recommends ca-certificates; \
    rm -rf /var/lib/apt/lists/*; useradd --uid 10001 --user-group --no-create-home --shell /usr/sbin/nologin stakegate
COPY --from=builder /app/target/release/stakegate /usr/local/bin/stakegate
USER 10001
EXPOSE 8080
ENV STAKEGATE_LOG_JSON=true STAKEGATE_HOST=0.0.0.0 STAKEGATE_PORT=8080
ENTRYPOINT ["/usr/local/bin/stakegate"]
CMD ["serve"]
