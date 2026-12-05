# AGENTS.md

- Keep changes small and focused on the issue.
- Every behavior change gets a unit test.
- Before you commit, run: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- No new dependencies.
