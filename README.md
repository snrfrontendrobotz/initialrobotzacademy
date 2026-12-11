# Robotz Platform Monorepo

Production-grade frontend monorepo + Rust backend foundation for RobotzAcademy.

## Workspace Layout

- `apps/web-marketing`: marketing site
- `apps/web-academy`: academy product app
- `apps/web-builder`: builder app shell
- `apps/web-investor`: investor app shell
- `apps/web-admin`: admin app shell
- `packages/ui`: shared UI, semantic theme provider, app shell, token styles
- `packages/config`: shared Tailwind/TS/ESLint/Prettier config
- `packages/types`: shared cross-app types
- `packages/sdk`: shared SDK placeholder
- `services/api-gateway`: Rust (Axum) API gateway + SQLx migrations
- `infra/nginx`: Nginx host-routing templates (HTTP/HTTPS)
- `docs/local-dev`: local env and Nginx/API setup docs
- `docs/architecture`: architecture docs

## Frontend Theming and Tokens

All shared components use semantic Tailwind classes only:

- `bg-background`, `text-foreground`
- `bg-card`, `text-card-foreground`
- `bg-primary`, `text-primary-foreground`
- `border-border`, `ring-ring`

Token files:

- `packages/ui/src/styles/tokens.css`
- `packages/ui/src/styles/themes/marketing.css`
- `packages/ui/src/styles/themes/academy.css`
- `packages/ui/src/styles/themes/builder.css`
- `packages/ui/src/styles/themes/investor.css`
- `packages/ui/src/styles/themes/admin.css`

## Environment Variables

Copy values from `.env.example`.

Frontend URL vars:

- `NEXT_PUBLIC_MARKETING_URL`
- `NEXT_PUBLIC_ACADEMY_URL`
- `NEXT_PUBLIC_BUILDER_URL`
- `NEXT_PUBLIC_INVESTOR_URL`
- `NEXT_PUBLIC_ADMIN_URL`
- `NEXT_PUBLIC_API_BASE_URL`

Backend core vars:

- `DATABASE_URL`
- `JWT_SECRET`
- `ADMIN_API_TOKEN`
- `CORS_ALLOWLIST`
- `API_HOST` / `API_PORT` (defaults `0.0.0.0:9100`)
- `PUBLIC_BASE_URL` (public API URL)

## Commands

Frontend:

- `pnpm install`
- `pnpm lint`
- `pnpm build`
- `pnpm build:static`
- `pnpm preview:static`

Backend:

- `pnpm dev:api` (helper script)
- `cd services/api-gateway && cargo run`
- `cd services/api-gateway && sqlx migrate run --source migrations --database-url "$DATABASE_URL"`

## Static + Nginx

Use templates:

- `infra/nginx/robotzacademy.conf.template`
- `infra/nginx/robotzacademy-https.conf.template`

Static frontend output folders:

- `apps/web-marketing/dist`
- `apps/web-academy/dist`
- `apps/web-builder/dist`
- `apps/web-investor/dist`
- `apps/web-admin/dist`

API expected public URL:

- `https://api.robotzacademy.test:8450`

## Docs

- Frontend/Nginx env setup: `docs/local-dev/env.md`, `docs/local-dev/nginx.md`
- Local API setup: `docs/local-dev/api.md`
- Backend architecture and migration ownership: `docs/architecture/backend.md`
- API service guide: `services/api-gateway/README.md`
