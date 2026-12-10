FROM rust:1.99 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --locked
FROM rust:1.99
WORKDIR /app
COPY --from=build /app/target/release/course-ai-capstone ./app
COPY resources/views ./resources/views
COPY public ./public
RUN mkdir -p storage/app storage/logs
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["./app"]
