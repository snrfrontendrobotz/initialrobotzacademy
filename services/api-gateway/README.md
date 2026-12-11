# RobotzAcademy API Gateway (Rust / Axum)

Production-grade API foundation for RobotzAcademy static frontends.

## Local runtime topology

- Frontend hostnames are served statically via Nginx + HTTPS.
- Nginx should reverse proxy:
  - `https://api.robotzacademy.test:8450` -> `http://127.0.0.1:9100`
- API process listens on `API_HOST:API_PORT` (default `0.0.0.0:9100`).

## Required environment variables

Minimum required:

- `DATABASE_URL`
- `JWT_SECRET`

Commonly used:

- `API_HOST` (default `0.0.0.0`)
- `API_PORT` (default `9100`)
- `PUBLIC_BASE_URL` (default `http://{API_HOST}:{API_PORT}`)
- `CORS_ALLOWLIST` (comma-separated frontend origins)
- `ADMIN_API_TOKEN` (temporary admin protection)
- `STORAGE_DRIVER` (`local` or `s3`)
- `STORAGE_LOCAL_ROOT` (default `./storage-data`)
- `MAX_UPLOAD_MB` (default `200`)
- `UPLOAD_ALLOWED_MIME` (default allowlist)
- `RUST_LOG` (default `info`)

If `STORAGE_DRIVER=s3`, also set:

- `S3_BUCKET`
- `S3_REGION`
- `S3_ACCESS_KEY_ID`
- `S3_SECRET_ACCESS_KEY`

See `services/api-gateway/.env.example`.

## Run locally

From repo root:

```bash
bash ./scripts/dev-api.sh
```

Or manually:

```bash
cd services/api-gateway
sqlx migrate run --source migrations --database-url "$DATABASE_URL"
cargo run
```

## Migrations (SQLx)

This service owns schema with SQLx migrations in `services/api-gateway/migrations`.

Run migrations:

```bash
cd services/api-gateway
sqlx migrate run --source migrations --database-url "$DATABASE_URL"
```

Check migration status:

```bash
cd services/api-gateway
sqlx migrate info --source migrations --database-url "$DATABASE_URL"
```

Create a new migration:

```bash
cd services/api-gateway
sqlx migrate add <snake_case_change_name>
```

## Validation commands

```bash
cd services/api-gateway
cargo fmt
cargo clippy --all-targets --all-features
cargo test
```

## API route baseline

- `GET /healthz`
- `GET /readyz`
- `GET /v1/meta`
- `POST /v1/identity/users`
- `GET /v1/identity/siws/nonce`
- `POST /v1/identity/siws/verify`
- `GET|PUT /v1/identity/admin/robotzpay-config`
- `POST /v1/media/uploads/init`
- `POST /v1/media/uploads/finalize`
- `GET /v1/media/uploads/:id`
- `POST /v1/media/uploads/:id/bytes` (local storage mode)
- `POST /v1/media/video-sessions`
- `GET /v1/media/video-sessions/:id`

## Security baseline included

- CORS allowlist from env (`CORS_ALLOWLIST`)
- Request ID propagation (`X-Request-Id`)
- Security headers middleware
- Rate-limit layer scaffold (env-tunable)
- Admin token guard (`ADMIN_API_TOKEN`)
