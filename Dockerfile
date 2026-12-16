# syntax=docker/dockerfile:1

# Static single-binary image (NF-8): the React build is embedded into a
# musl-linked binary, which runs on `scratch` as a non-root user.

FROM node:22-alpine AS frontend
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

FROM rust:1.98-alpine AS chef
# C toolchain for aws-lc-sys (rustls' crypto provider).
RUN apk add --no-cache musl-dev cmake make perl
RUN cargo install cargo-chef --locked --version 0.1.78
WORKDIR /app/backend

# Reduces the backend to what decides its dependencies (Cargo.toml, Cargo.lock).
# The recipe only changes when they do.
FROM chef AS planner
COPY backend/ ./
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS backend
# Dependencies in their own layer: cached until the recipe changes, so a code
# or frontend change compiles only the project itself.
COPY --from=planner /app/backend/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY backend/ ./
# After the dependencies, so a frontend change does not rebuild them.
COPY --from=frontend /app/frontend/dist /app/frontend/dist
# The query! macros check SQL against backend/.sqlx instead of a database.
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked \
    && cp target/release/waszocken /waszocken
# scratch has no shell: prepare the writable directories here.
RUN mkdir -p /rootfs/data /rootfs/tmp \
    && chown 65532:65532 /rootfs/data \
    && chmod 1777 /rootfs/tmp

FROM scratch
COPY --from=backend /rootfs/ /
COPY --from=backend /waszocken /waszocken
ENV DATABASE_URL=sqlite:///data/waszocken.db \
    BACKUP_DIR=/data/backups \
    BIND_ADDR=0.0.0.0:3000
USER 65532:65532
VOLUME /data
EXPOSE 3000
ENTRYPOINT ["/waszocken"]
