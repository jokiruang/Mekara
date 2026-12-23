FROM node:22-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY public ./public
COPY resources ./resources
COPY src/frontend ./src/frontend
RUN npm run build

FROM rust:1-slim-trixie AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake pkg-config && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release --locked --bin mekara

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home mekara
WORKDIR /app
COPY --from=backend /app/target/release/mekara ./mekara
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY docker/start.sh ./start.sh
RUN mkdir -p storage/app/private storage/logs && chown -R mekara storage
USER mekara
ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0
CMD ["bash", "./start.sh"]
