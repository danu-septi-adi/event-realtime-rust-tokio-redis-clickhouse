FROM rust:1.83-slim AS build
WORKDIR /app
ARG SERVICE_DIR=event-processor
COPY ${SERVICE_DIR}/Cargo.* ./
COPY ${SERVICE_DIR}/src ./src
RUN cargo build --release && cp target/release/${SERVICE_DIR} /server

FROM debian:bookworm-slim
COPY --from=build /server /server
USER 1001
EXPOSE 8601 8602
ENTRYPOINT ["/server"]
