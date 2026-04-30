# Repository Guidelines

## Project Structure

- `src/`: SvelteKit frontend routes, components, stores, and styles.
- `src-tauri/`: Rust backend for Tauri commands, database access, and local app services.
- `static/`: Static assets served by the frontend.
- `build/`, `.svelte-kit/`, `node_modules/`, and `src-tauri/target/`: generated output, not committed.

## Build, Test, and Development Commands

- `npm run dev`: Run the SvelteKit frontend dev server.
- `npm run build`: Build the frontend bundle.
- `npm run preview`: Preview the built frontend.
- `npm run check`: Run Svelte type checks after `svelte-kit sync`.
- `npm run tauri dev`: Run the full Tauri app.
- `npm run tauri build`: Build the desktop app.
- `cargo test` in `src-tauri/`: Run Rust tests.

## Coding Style

- Frontend: Svelte 5 with runes (`$state`, `$derived`, `$effect`).
- Backend: Rust with `snake_case` functions and variables.
- Tauri API payloads use `serde` `camelCase`.
- Prefer existing command naming patterns: `get_*`, `create_*`, `update_*`, `delete_*`.

## Testing

- Use `npm run check` for frontend type safety.
- Run `cargo test` in `src-tauri/` for backend changes.
- For UI changes, verify manually in `npm run tauri dev`.

## Data and Secrets

- Runtime data belongs under the user app data directory, not in the repository.
- Do not commit `*.db`, local config, tokens, API keys, generated exports, or personal health data.
- Treat import/export and backup flows as data-safety-sensitive code.

## Public Repository Hygiene

- Keep public docs aligned with the active diet tracker scope.
- Do not add local assistant experiments, private prompts, benchmark transcripts, or machine-specific paths.
- Before public release, follow `docs/PUBLIC_RELEASE_CHECKLIST.md`.
