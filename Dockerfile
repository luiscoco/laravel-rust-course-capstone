# syntax=docker/dockerfile:1
FROM rust:1.99 AS build
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --jobs 4 --features production-services \
    && mkdir -p /out \
    && cp target/release/course-ai-capstone /out/app
FROM rust:1.99
WORKDIR /app
COPY --from=build /out/app ./app
COPY resources/views ./resources/views
COPY public ./public
RUN mkdir -p storage/app storage/logs
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["./app"]
