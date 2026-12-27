# dockerfile: From 2 GB to 100 MB
#
# A container image is a small file system with your program in it. This file is
# the recipe. It works, but nobody should run it in production.
#
# Each instruction makes a layer, and Docker keeps the layers. If nothing has
# changed up to a line, that line isn't run again. The first change makes all
# the lines below it run again.
#
# An image can be built in stages. Only the last stage is shipped:
#
#     FROM golang:1.25-trixie AS builder
#     ...
#     FROM debian:trixie-slim
#     COPY --from=builder /src/tool /usr/local/bin/tool
#
# YOUR TASK: rewrite the recipe for the program `shop`. Docker isn't needed, the
# tests only read this file.
#   1. Two stages. The last one has no compiler and no sources: they make the
#      image big, and are useful to an attacker.
#   2. Fixed versions (rust:1.94-trixie, debian:trixie-slim). `latest` is
#      something else tomorrow. Both must be the same Debian, or the program
#      may ask for a C library that is newer than the one that is there.
#   3. A change in src/ must not compile all dependencies again. So build once
#      with only Cargo.toml, Cargo.lock and an empty main, before src/ is copied.
#   4. Build with --release and with --locked, which uses Cargo.lock as it is.
#   5. Don't run as root. `USER 10001` is enough for a program without files.
#   6. Start the program itself, not a shell that starts it: ["like", "this"].
#      Otherwise the shell gets the signal to stop, and your program doesn't.
#   7. Passwords come from outside when the container starts. Whoever has the
#      image can read everything in it.
#
# Check it:  cargo run -- check dockerfile
# Stuck?     cargo run -- hint dockerfile

FROM rust:latest
WORKDIR /app
ENV DATABASE_PASSWORD=hunter2
COPY . .
RUN cargo build
EXPOSE 8080
CMD cargo run
