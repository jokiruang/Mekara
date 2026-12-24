FROM node:24-slim AS frontend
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
# Dependensi dibuild lebih dulu dengan kode kosong, supaya tersimpan di cache selama Cargo.lock tidak berubah.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && touch src/lib.rs && echo 'fn main() {}' > src/main.rs && cargo build --release --locked --bin mekara && rm -rf src
COPY build.rs ./
COPY .cargo ./.cargo
COPY database ./database
COPY resources ./resources
COPY src ./src
RUN find src -name '*.rs' -exec touch {} + && cargo build --release --locked --bin mekara

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 mekara
WORKDIR /app
COPY --from=backend /app/target/release/mekara ./mekara
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY docker/start.sh docker/healthcheck.sh ./
RUN mkdir -p storage/app/private storage/logs && chown -R mekara storage
USER mekara
ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 CMD ["bash", "./healthcheck.sh"]
CMD ["bash", "./start.sh"]
