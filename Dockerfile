# Stage 1: build
FROM rust:1-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Stage 2: run
FROM debian:trixie-slim
WORKDIR /app
COPY --from=builder /app/target/release/portaOne /usr/local/bin/portaOne
COPY input.txt .
CMD ["portaOne"]