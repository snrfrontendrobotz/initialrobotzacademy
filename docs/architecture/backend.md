# Backend Architecture (Option A: Rust + SQLx)

## Ownership model

- **Primary backend:** `services/api-gateway` (Rust / Axum)
- **Database schema ownership:** SQLx migrations in `services/api-gateway/migrations`
- **Legacy Prisma:** archived under `archive/legacy-prisma/prisma` (reference only)

## Why Option A

- Keeps static frontend deployment simple while centralizing backend logic in Rust.
- Enables strict, reviewable SQL migrations with clear ordering and ownership.
- Provides a clean migration path toward service decomposition later.

## Runtime topology

- Frontends: static exports served by Nginx host routing
- API gateway: Axum service on `localhost:9100`
- Public API endpoint: `https://api.robotzacademy.test:8450` (via Nginx proxy)
- Database: Postgres

## API design conventions

- Versioned routes under `/v1`
- Health probes:
  - `/healthz`
  - `/readyz` (DB check)
- Consistent JSON error schema with `code`, `message`, and `request_id`
- Request ID propagation via `X-Request-Id`

## Security baseline

- CORS allowlist from env (`CORS_ALLOWLIST`)
- Security response headers middleware
- Admin endpoint guard via temporary `ADMIN_API_TOKEN`
- JWT middleware scaffold for future identity expansion
- Upload validation (MIME allowlist + max size)

## Storage strategy

- Local storage driver for development
- S3 driver with pre-signed upload URL support
- Direct-to-storage flow:
  1. `uploads/init`
  2. client upload
  3. `uploads/finalize`

## SQLx migration workflow

1. Add migration:
   - `cd services/api-gateway`
   - `sqlx migrate add <name>`
2. Apply migration:
   - `sqlx migrate run --source migrations --database-url "$DATABASE_URL"`
3. Inspect status:
   - `sqlx migrate info --source migrations --database-url "$DATABASE_URL"`

## Migration policy

- Use timestamped SQL files (`YYYYMMDDHHMMSS_description.sql`)
- Keep migrations focused and ordered
- Avoid mixed migration systems (Prisma is archived)
