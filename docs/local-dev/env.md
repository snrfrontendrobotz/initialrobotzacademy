# Local Environment Variables

All app-to-app navigation URLs are env-driven.

Set these vars in your `.env` (root) or per-app env files:

- `NEXT_PUBLIC_MARKETING_URL`
- `NEXT_PUBLIC_ACADEMY_URL`
- `NEXT_PUBLIC_BUILDER_URL`
- `NEXT_PUBLIC_INVESTOR_URL`
- `NEXT_PUBLIC_ADMIN_URL`
- `NEXT_PUBLIC_API_BASE_URL`
- `DATABASE_URL`
- `JWT_SECRET`
- `ADMIN_API_TOKEN`
- `CORS_ALLOWLIST`
- `API_HOST`
- `API_PORT`
- `PUBLIC_BASE_URL`

Recommended local values for Nginx host-based HTTPS:

- `NEXT_PUBLIC_MARKETING_URL=https://robotzacademy.test:8450`
- `NEXT_PUBLIC_ACADEMY_URL=https://academy.robotzacademy.test:8450`
- `NEXT_PUBLIC_BUILDER_URL=https://builder.robotzacademy.test:8450`
- `NEXT_PUBLIC_INVESTOR_URL=https://investor.robotzacademy.test:8450`
- `NEXT_PUBLIC_ADMIN_URL=https://admin.robotzacademy.test:8450`
- `NEXT_PUBLIC_API_BASE_URL=https://api.robotzacademy.test:8450`

Recommended backend values:

- `API_HOST=0.0.0.0`
- `API_PORT=9100`
- `PUBLIC_BASE_URL=https://api.robotzacademy.test:8450`
- `CORS_ALLOWLIST=https://robotzacademy.test:8450,https://academy.robotzacademy.test:8450,https://builder.robotzacademy.test:8450,https://investor.robotzacademy.test:8450,https://admin.robotzacademy.test:8450`

Service-specific reference:

- `services/api-gateway/.env.example`

These URLs should match your hostnames and Nginx server blocks.
