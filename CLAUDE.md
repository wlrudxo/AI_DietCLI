# CLAUDE.md

This file provides development guidance for AI Diet.

## Project Overview

AI Diet is a Tauri desktop app for local diet tracking.

- Frontend: SvelteKit 2, Svelte 5, Tailwind CSS 4
- Backend: Rust, Tauri 2, SeaORM
- Database: SQLite under the user's app data directory

## Current Scope

The app manages:

- meals
- exercises
- weights
- daily notes
- exercise notes
- dashboard summaries
- database backup, export, import, and restore
- text health-data exports

Older assistant and messaging experiments are not part of the active architecture.

## Architecture

### Frontend

- `src/routes/` contains the dashboard and settings pages.
- `src/lib/components/` contains reusable UI components.
- `src/lib/stores/dbWatcher.svelte.ts` polls DB timestamps so pages can refresh when local data changes.
- `src/lib/stores/settingsStore.ts` owns UI preferences such as tray minimize and autostart.

### Backend

- `src-tauri/src/commands/` exposes Tauri commands.
- `src-tauri/src/services/diet/` contains diet-domain logic.
- `src-tauri/src/db/` owns schema setup, AppData path handling, and backup/import/export helpers.
- `src-tauri/src/bin/diet_cli.rs` provides a Rust CLI entry point for deterministic local data operations.

## Data Conventions

- Tauri payloads use camelCase via `#[serde(rename_all = "camelCase")]`.
- Database columns remain snake_case.
- User-facing dates use `YYYY-MM-DD`.
- Audit fields use timestamps.

## Development Commands

```bash
npm install
npm run dev
npm run tauri dev
npm run check

cd src-tauri
cargo test
```

## Review Focus

Prioritize:

- data safety
- AppData path correctness
- backup, import, export, and restore behavior
- CRUD correctness
- frontend/backend payload alignment
- avoiding committed personal data or local machine paths
