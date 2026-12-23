# BrowS3r

An S3 file browser and manager built with a Rust/Axum API backend and a Vue 3 single-page frontend.

## Installation

1. Clone the repository:

```bash
git clone https://github.com/yourusername/brows3r.git
cd brows3r
```

2. Copy the example environment file:

```bash
cp .env.example .env
```

3. Configure your environment variables in `.env`:

```env
DATABASE_URL=postgres://username:password@localhost:5432/brows3r
SECRET_KEY=your-secret-key-change-in-production

S3_URL=http://localhost:9000
S3_REGION=us-east-1
S3_BUCKET=mybucket
S3_ACCESS_KEY_ID=minioadmin
S3_ACCESS_KEY_SECRET=minioadmin
```

4. Build the Vue frontend:

```bash
cd frontend
npm ci
npm run build
cd ..
```

5. Build and run the Rust backend:

```bash
cargo build --release
cargo run --release
```

The application will be available at `http://localhost:8000`.

### Frontend Development

Run the Vite dev server on `http://localhost:5173`; API requests are proxied to the Rust backend on port `8000`:

```bash
cd frontend
npm run dev
```

The backend serves the built frontend from `frontend/dist` by default. Override this directory with the `FRONTEND_DIST` environment variable.

### Building with LDAP Support

To enable LDAP authentication, build with the `ldap` feature flag:

```bash
cargo build --release --features ldap
```

Configure LDAP settings in your `.env`:

```env
AUTH_LDAP_SERVER_URI=ldap://localhost:389
AUTH_LDAP_BIND_DN=cn=admin,dc=example,dc=com
AUTH_LDAP_BIND_PASSWORD=password
AUTH_LDAP_USER_DN_TEMPLATE=uid=%(user)s,ou=users,dc=example,dc=com
AUTH_LDAP_GROUP_SEARCH=ou=groups,dc=example,dc=com
```

## Development

### Running Tests

```bash
# Run tests
cargo test

# Run tests with LDAP support
cargo test --features ldap

# Run with logging
RUST_LOG=debug cargo test
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint with clippy
cargo clippy

# Check without building
cargo check

# Frontend type check and production build
cd frontend && npm run build
```

## Docker Deployment

The Docker image builds both the Vue frontend and the Rust backend.

```bash
docker build -t brows3r:latest .
```

Run with Docker:

```bash
docker run -d \
  -p 8000:8000 \
  -e DATABASE_URL=postgres://user:pass@postgres:5432/brows3r \
  -e SECRET_KEY=your-secret-key \
  -e S3_URL=http://your-s3:9000 \
  -e S3_REGION=us-east-1 \
  -e S3_BUCKET=mybucket \
  -e S3_ACCESS_KEY_ID=access_key \
  -e S3_ACCESS_KEY_SECRET=secret_key \
  brows3r:latest
```

## API Routes

### Auth Routes

- `GET /api/session` - Return the current session user, if any
- `POST /api/login` - Authenticate with `{ "username", "password" }`
- `POST /api/logout` - Destroy the current session

### Browser Routes (Protected)

- `GET /api/browse` - List root directory
- `GET /api/browse/{path}` - List directory contents
- `POST /api/directories` - Create a directory (`{ "path", "new_dir" }`)
- `DELETE /api/objects/{path}` - Delete a file, or a directory when the path ends with `/`
- `GET /api/download/{path}` - Download a file
- `POST /api/upload` - Upload a file using multipart fields `path` and `file` (max 100MB)

### User Routes

- `GET /api/users` - List users (protected)

### Health & Metrics Routes

- `GET /health` - Liveness probe
- `GET /ready` - Readiness probe (checks database)
- `GET /metrics` - Prometheus metrics

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | Yes | `postgres://localhost/brows3r` | PostgreSQL connection string |
| `SECRET_KEY` | Yes | - | Secret key for session signing (min 32 chars) |
| `FRONTEND_DIST` | No | `frontend/dist` | Directory containing the built Vue frontend |
| `S3_URL` | Yes | - | S3 endpoint URL |
| `S3_REGION` | Yes | - | S3 region |
| `S3_BUCKET` | Yes | - | S3 bucket name |
| `S3_ACCESS_KEY_ID` | Yes | - | S3 access key ID |
| `S3_ACCESS_KEY_SECRET` | Yes | - | S3 secret access key |
| `AUTH_LDAP_SERVER_URI` | No* | - | LDAP server URI |
| `AUTH_LDAP_BIND_DN` | No* | - | LDAP bind DN |
| `AUTH_LDAP_BIND_PASSWORD` | No* | - | LDAP bind password |
| `AUTH_LDAP_USER_DN_TEMPLATE` | No* | - | LDAP user DN template |
| `AUTH_LDAP_GROUP_SEARCH` | No* | - | LDAP group search base |

*Required when using the `ldap` feature
