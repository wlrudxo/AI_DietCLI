# Public Release Checklist

Use this before converting the repository to public.

## Current Cleanup

The public working tree should not include:

- personal health databases or exports
- conversation summaries or prompt transcripts
- local assistant benchmark harnesses
- stale Slack, Telegram, Claude, OpenRouter, or prompt-management docs
- repo-local MCP/skill tooling with machine-specific paths
- generated build output or dependency folders

## Required Order

1. Clean the tracked working tree.
   - Remove sensitive files and lab-only tooling.
   - Refresh public docs so they describe only the active diet tracker.
   - Keep runtime data under AppData, never in the repo.

2. Scan the current tree.
   - Run `git grep` for tokens, credentials, local paths, names, and health transcript terms.
   - Run `git status --ignored` and confirm ignored runtime artifacts are not tracked.
   - Check that README links point to existing files.

3. Verify the app still builds.
   - Run `npm run check`.
   - Run `npm run build`.
   - Run `cargo test` in `src-tauri/`.

4. Decide the history strategy.
   - If any sensitive file ever existed in history, do not flip the existing repository to public.
   - Prefer a new public repository from a clean tree, or rewrite/squash history before publication.
   - After rewriting, re-run history scans before pushing.

5. Publish from a clean clone.
   - Clone the candidate public repository into a fresh directory.
   - Run the scans and build checks again.
   - Only then change visibility or push to the public remote.

## Scan Commands

Current tree scan:

```bash
git grep -n -i \
  -e "api_key" \
  -e "secret" \
  -e "token" \
  -e "bearer" \
  -e "authorization" \
  -e "password" \
  -e "xox" \
  -e "sk-" \
  -e "AppData/Roaming" \
  -e "/mnt/c/Users" \
  -e "/mnt/e" \
  -- . ':!package-lock.json' ':!src-tauri/Cargo.lock'
```

History scan after rewriting or creating the public candidate:

```bash
git grep -n -i \
  -e "api_key" \
  -e "secret" \
  -e "token" \
  -e "bearer" \
  -e "authorization" \
  -e "password" \
  -e "xox" \
  -e "sk-" \
  -e "Mounjaro" \
  -e "AppData/Roaming" \
  -e "/mnt/c/Users" \
  -e "/mnt/e" \
  $(git rev-list --all) \
  -- . ':!package-lock.json' ':!src-tauri/Cargo.lock'
```

Ignored artifact check:

```bash
git status --ignored --short
```

## Notes

- A deletion commit does not remove sensitive data from history.
- If the existing private repo contains sensitive history, publish a clean-history copy instead of changing the current repository visibility.
