# AGENTS.md

## Project Purpose

This repository is a small Rust financial calculation engine for analyzing long-term investment fee drag.

## Working rules

- Keep every task small.
- Do not generate more than 150 lines of code without asking.
- Prefer simple Rust over clever Rust.
- Explain the plan before editing.
- After editing, summarize every file changed.
- Do not add dependencies without asking first.
- Every calculation must have tests.
- Every public function must have documentation.
- No frontend.
- No web server.
- No AI calls.
- No database.

## Commands

Run these before considering work complete:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
```

## Done means
- Code compiles
- Tests pass
- Public APIs are documented
- README or docs are updated if behavior is changed.
