# AI Diet Rust CLI Guide

This guide documents the Rust CLI that shares the app's diet-domain logic.

## Purpose

- Read and write meals, exercises, weights, notes, and dashboards from one CLI entry point.
- Use the same app data database and config paths as the Tauri app by default.
- Emit JSON for both success and error responses.

## Entry Point

From the repository root:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- --help
```

After building the binary, direct execution is also supported:

```bash
src-tauri/target/debug/diet_cli --help
```

Optional path overrides:

```bash
src-tauri/target/debug/diet_cli --db /path/to/ai_diet.db --config /path/to/config.json info show
```

## Rules

- Dates use `YYYY-MM-DD`.
- If date is omitted, the CLI uses the app's default date rule.
- Read-only commands open the database in read-only mode.
- Write commands create or migrate the database schema if needed.
- Use `weight upsert` for normal daily weight records.
- If a delete target is ambiguous, list records first and delete by `id`.
- Nutrition fields should be included when creating meal records whenever they are known.
- Some nullable fields accept the literal `null`, for example `--note null`.

## Common Commands

Meal create:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- meal create --date 2026-03-06 --meal-type dinner --name "Sample dinner" --calories 650 --protein 32 --carbs 28 --fat 42
```

Meal list:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- meal list --date 2026-03-06
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- meal list --days 7
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- meal list --start-date 2026-03-01 --end-date 2026-03-07
```

Exercise create and list:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- exercise create --date 2026-03-06 --name "Running" --duration 30
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- exercise list --date 2026-03-06
```

Exercise note:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- exercise_note create --date 2026-03-06 --title "Back day" --content "Final sets were difficult."
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- exercise_note get --date 2026-03-06
```

Weight upsert and list:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- weight upsert --date 2026-03-06 --weight 72.0 --body-fat-percentage 18.0
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- weight list --start-date 2026-03-01 --end-date 2026-03-07
```

Dashboard:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- dashboard read --date 2026-03-06
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- dashboard read --days 7
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- dashboard monthly-summary
```

Daily note:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- daily_note create --date 2026-03-06 --content "Training was skipped."
```

Info:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin diet_cli -- info show
```

## Response Shape

Success:

```json
{
  "status": "success",
  "action": "meal.list",
  "message": "1 row(s)",
  "dbPath": "...",
  "data": {}
}
```

Error:

```json
{
  "status": "error",
  "action": "meal.delete",
  "message": "not found: id=12",
  "dbPath": "..."
}
```

Callers should trust `status` first. If a write succeeds and exact display data is needed, run a follow-up read.
