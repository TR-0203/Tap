# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

TR-Factory is an AI-driven full-stack application factory using a monorepo structure with Rust (Axum) backend and multiple React frontends (Astro, Taro, Vite).

## Development Commands

```bash
# Root-level commands (run from repo root)
pnpm dev:server      # Rust backend with hot reload (cargo watch)
pnpm dev:web         # Astro C-end (port 3000)
pnpm dev:admin       # React B-end admin (port 3001)
pnpm dev:app         # Taro mobile dev
pnpm build:server    # Release build for Rust
pnpm build:web       # Production build for Astro
pnpm gen:types       # Generate types from OpenAPI schema

# Individual app commands
cd apps/server-rust && cargo test              # Run Rust tests
cd apps/server-rust && cargo watch -x run      # Dev with reload
cd apps/web-astro && pnpm dev                  # Astro dev server
cd apps/admin-react && pnpm dev                # Vite dev server
cd apps/app-taro && pnpm dev:h5                # Taro H5 dev

# Docker
cd infra/docker && docker-compose up -d        # Start all services
```

## Architecture

### Monorepo Structure

```
apps/
  server-rust/         # Axum + SeaORM backend (port 8080)
  web-astro/           # Astro + React, SSR mode (port 3000)
  app-taro/            # Taro React for mini-programs/H5/App
  admin-react/         # Vite + React 19 admin (port 3001)
packages/
  contract/            # OpenAPI YAML schema - single source of truth
  ui-shared/           # Tailwind-only pure function components
  logic-hooks/         # Cross-platform React hooks
```

### AI Injection Points

When adding business logic, only modify these locations:

**Backend (Rust):**
- `apps/server-rust/src/routes.rs` - Add routes at `// [AI_ROUTE_INJECTION]` marker
- `apps/server-rust/src/business/` - Business logic implementations
- `apps/server-rust/src/entities/` - SeaORM entity models

**Frontend (React):**
- `apps/web-astro/src/pages/` - Astro pages
- `apps/app-taro/src/pages/` - Taro pages
- `packages/ui-shared/src/components/` - Shared pure function components only

### Critical Constraints

1. **Contract First**: Check `packages/contract/schema.yaml` before writing any API code. Never modify field names without updating YAML.
2. **Tailwind Only**: Never write CSS files. Use Tailwind classes exclusively.
3. **Pure Functions Only**: All components in `ui-shared` must be pure functions (no side effects).
4. **No Config Changes**: Never modify turbo.json, tsconfig.json, or other config files.

### Technology Stack

- **Backend**: Rust (Axum 0.7, Sea-ORM 0.12, Tokio)
- **Frontend**: React 19, TanStack Query, Lucide React icons
- **Styling**: Tailwind CSS exclusively
- **Cross-platform**: Taro uses `@tarojs/plugin-html` for standard HTML tag support

### Ports

- 8080: server-rust (API)
- 3000: web-astro (C-end)
- 3001: admin-react (B-end)
- 5432: PostgreSQL (via Docker)

### Orchestrator Config

See `orchestrator.config` for AI-specific project metadata and injection rules.

### Validation Protocol (Hard Rules)
Zero-Warning Policy: AI-generated code must pass cargo check and pnpm lint without warnings.

Physical Sandbox: Before final submission, code is executed in a Docker sandbox. If pnpm build fails, the AI node must fix the error using the provided stderr log.

Schema Sync: If the AI changes the schema.yaml, it MUST trigger pnpm gen:types and update all referencing frontend/backend code in a single atomic operation.


### Cross-Platform Component Rules
Environment Awareness: All ui-shared components must check for the execution environment. Use if (process.env.TARO_ENV) for mini-program specific logic.

Tag Constraints: Only use standard HTML5 tags (div, p, span, img). Taro's plugin-html will handle the mapping. Avoid <ul>/<li> as they have inconsistent styling across mini-programs.

Styling: Tailwind classes are mandatory. Avoid arbitrary values (e.g., w-[123px]) unless absolutely necessary.


### AI Injection Protocols (The Anchors)
When modifying existing files, you MUST insert/replace code strictly between these specific comment pairs:

Routes: // [AI_START:ROUTE] and // [AI_END:ROUTE]

Imports: // [AI_START:IMPORT] and // [AI_END:IMPORT]

Store/State: // [AI_START:STATE] and // [AI_END:STATE]

Note: Do NOT delete the tags themselves. The orchestrator uses these to parse your output.