# Local API Development

## Endpoint expectation

Static web apps call:

- `NEXT_PUBLIC_API_BASE_URL=https://api.robotzacademy.test:8450`

Nginx should reverse proxy this host/port to:

- `http://127.0.0.1:9100`

## Environment setup

1. Copy `services/api-gateway/.env.example` values into root `.env` or shell env.
2. Ensure at least:
   - `DATABASE_URL`
   - `JWT_SECRET`
   - `ADMIN_API_TOKEN`

## Start API quickly

From repo root:

- `bash ./scripts/dev-api.sh`

This will:
- load `.env`
- run SQLx migrations
- run `cargo run` for `services/api-gateway`

## Manual flow

```bash
cd services/api-gateway
sqlx migrate run --source migrations --database-url "$DATABASE_URL"
cargo run
```

## CORS allowlist

Set `CORS_ALLOWLIST` to the frontend hosts served by local Nginx:

- `https://robotzacademy.test:8450`
- `https://academy.robotzacademy.test:8450`
- `https://builder.robotzacademy.test:8450`
- `https://investor.robotzacademy.test:8450`
- `https://admin.robotzacademy.test:8450`
