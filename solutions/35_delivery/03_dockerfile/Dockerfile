# dockerfile: From 2 GB to 100 MB (one possible solution)

FROM rust:1.94-trixie AS builder
WORKDIR /app

# First the dependencies, which change rarely. Cargo needs some main.rs, so make
# an empty one. Docker keeps this layer until Cargo.toml or Cargo.lock change.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -r src

# Then our own code, which changes all the time. COPY keeps the old file times,
# so `touch` tells Cargo that this main.rs is newer than the empty one.
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

# Only this stage is shipped.
FROM debian:trixie-slim
COPY --from=builder /app/target/release/shop /usr/local/bin/shop
# A number and not a name: Kubernetes can check that it isn't root.
USER 10001
EXPOSE 8080
# The program is process 1 and gets SIGTERM directly.
ENTRYPOINT ["/usr/local/bin/shop"]
