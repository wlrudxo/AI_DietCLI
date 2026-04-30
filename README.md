# AI_DietCLI

Local-first diet tracking CLI and desktop companion built with Tauri 2, SvelteKit, and Rust.

AI_DietCLI is designed so AI agents can manage meals, exercises, weights, daily notes, exercise notes, and dashboard summaries through a deterministic Rust CLI backed by a local SQLite database.

## Features

- Deterministic Rust CLI for AI-managed diet records
- Meal tracking with calories, protein, carbs, and fat
- Exercise tracking with name and duration
- Daily weight and body composition records
- Daily notes and exercise notes
- Dashboard summaries for daily and recent ranges
- Local SQLite storage under the user app data directory
- Local database backup, import, export, and restore
- Optional Tauri desktop companion UI

## Stack

- SvelteKit and Svelte 5
- Tauri 2
- Rust
- SeaORM
- SQLite

## Prerequisites

- Node.js 18+
- Rust 1.70+
- Platform build tools required by Tauri

On Windows, install the Microsoft C++ build tools before building the Tauri app.

## Development

```bash
npm install
npm run tauri dev
```

Frontend-only development:

```bash
npm run dev
```

Static frontend build:

```bash
npm run build
```

Svelte type checks:

```bash
npm run check
```

Rust tests:

```bash
cd src-tauri
cargo test
```

## Project Layout

```text
AI_Diet/
├── src/              # SvelteKit frontend
├── src-tauri/        # Rust/Tauri backend
├── static/           # Static frontend assets
├── AGENTS.md         # Agent-facing repository instructions
├── CLAUDE.md         # Development notes
├── package.json
└── start.bat         # Windows development launcher
```

Generated directories such as `build/`, `.svelte-kit/`, `node_modules/`, and `src-tauri/target/` are ignored.

## Data Location

The app creates the runtime database outside the repository:

- Windows: `%APPDATA%/ai_diet/ai_diet.db`
- macOS: `~/Library/Application Support/ai_diet/ai_diet.db`
- Linux: `~/.local/share/ai_diet/ai_diet.db`

No runtime database or personal health data should be committed to this repository.

## Build

```bash
npm run tauri build
```

Typical bundle output locations:

- Windows: `src-tauri/target/release/bundle/nsis/`
- macOS: `src-tauri/target/release/bundle/macos/`
- Linux: `src-tauri/target/release/bundle/deb/`

## Public Release Notes

Before publishing a fork or changing repository visibility, run through [docs/PUBLIC_RELEASE_CHECKLIST.md](docs/PUBLIC_RELEASE_CHECKLIST.md). The checklist covers local data, generated artifacts, secret scans, and history cleanup.

## License

MIT. See [LICENSE](LICENSE).
