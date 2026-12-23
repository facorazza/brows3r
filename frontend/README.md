# BrowS3r frontend

Vue 3 + Vite single-page frontend for BrowS3r.

## Development

```bash
npm ci
npm run dev
```

The Vite dev server proxies `/api`, `/health`, `/ready`, and `/metrics` to the Rust backend on `http://localhost:8000`.

## Production build

```bash
npm run build
```

The build output is written to `dist/`, which the Rust backend serves by default. Run the backend from the repository root after building the frontend.
