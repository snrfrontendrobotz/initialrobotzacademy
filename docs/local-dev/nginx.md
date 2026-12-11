# Nginx Local Setup (Repo Templates)

This repository includes Nginx templates for host-based routing of static frontend builds.

Templates:

- `infra/nginx/robotzacademy.conf.template` (HTTP, port 8087)
- `infra/nginx/robotzacademy-https.conf.template` (HTTPS, port 8450)

API proxy note:

- Static frontend templates in this repo do not auto-configure API proxy blocks.
- Add a local server block for `api.robotzacademy.test` that proxies to `http://127.0.0.1:9100`.
- Keep HTTPS termination on port `8450` in your local Nginx setup.

## 1) Build static frontend outputs

Run:

- `pnpm build:static`

This generates:

- `apps/web-marketing/dist`
- `apps/web-academy/dist`
- `apps/web-builder/dist`
- `apps/web-investor/dist`
- `apps/web-admin/dist`

## 2) Hostname mapping

Add local host entries (example):

- `robotzacademy.test`
- `academy.robotzacademy.test`
- `builder.robotzacademy.test`
- `investor.robotzacademy.test`
- `admin.robotzacademy.test`
- `api.robotzacademy.test` (if your backend API is local)

## 3) mkcert (conceptual)

Generate local certificates for your hostnames with mkcert and update certificate paths in:

- `infra/nginx/robotzacademy-https.conf.template`

## 4) Configure Nginx from templates

- Copy a template to your local Nginx conf location.
- Replace `<ABSOLUTE_PATH_PLACEHOLDER>` with your repo absolute path.
- Ensure each `server_name` points to the correct `apps/*/dist` root.
- Reload Nginx after validation.

## 5) Ports

- HTTP template uses `8087`
- HTTPS template uses `8450`

No local system Nginx config is changed by this repo automatically.
