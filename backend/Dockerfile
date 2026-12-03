FROM rust:1.83-bookworm AS build
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/inferenceops /usr/local/bin/inferenceops
ENV INFERENCEOPS_BIND=0.0.0.0:8080 \
    INFERENCEOPS_DB=/data/inferenceops.db \
    INFERENCEOPS_DEMO=true
EXPOSE 8080
VOLUME ["/data"]
CMD ["inferenceops"]
