# Architecture Notes

This directory holds architecture decision records and diagrams for the Robotz platform.

Current baseline:
- Multi-app Next.js frontend monorepo in `apps/*`
- Shared semantic token system in `packages/ui`
- Shared config contracts in `packages/config`
- Backend foundation in `services/api-gateway` (Rust / Axum)

See backend details:
- `docs/architecture/backend.md`
