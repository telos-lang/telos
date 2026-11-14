# Telos System

Telos System is a standalone browser for package declarations, semantic queries, code sessions, and live runtime objects.

## Run locally

```sh
pnpm install
pnpm dev
```

The app expects a same-origin host API at `/_telos/system/v1/`. The repository does not have that session API yet, so the browser reports when the host is unavailable. It does not fill the workspace with fixture or sample data.

## Check the frontend

```sh
pnpm typecheck
pnpm build
```
