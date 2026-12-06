FROM rust:1-bookworm AS build
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY fixtures ./fixtures
COPY docs/openapi.json ./docs/openapi.json
COPY docs/swagger-ui ./docs/swagger-ui
RUN cargo build --release --locked

FROM debian:trixie-slim
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates postgresql-client-17 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home gateway
COPY --from=build /source/target/release/vinaphone-m2m-rust-api-gateway /usr/local/bin/gateway
COPY migrations ./migrations
USER gateway
ENV NODE_ENV=production HOST=0.0.0.0 PORT=3000
EXPOSE 3000
ENTRYPOINT ["gateway"]
CMD ["serve"]
