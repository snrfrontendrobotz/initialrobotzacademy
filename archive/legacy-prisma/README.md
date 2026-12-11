# Legacy Prisma Archive

This directory preserves the previous Prisma schema/migrations for historical reference only.

Status:
- **Archived / read-only**
- Active database ownership now lives in `services/api-gateway/migrations` via SQLx (Option A).

Rules:
- Do not add new Prisma migrations.
- Do not import Prisma client from `apps/*`.
- All new schema changes must be authored as SQLx migrations under `services/api-gateway/migrations`.
