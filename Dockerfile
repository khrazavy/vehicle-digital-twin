FROM rust:1.75 AS build

WORKDIR /app

COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=build /app/target/release/vehicle-digital-twin .

ENV VEHICLE_ID=vehicle-001

ENTRYPOINT ["./vehicle-digital-twin"]
