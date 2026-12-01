# Agent Instructions

## Release & Tagging

- **Always bump `[workspace.package] version` in `Cargo.toml` and update `docs/CHANGELOG.md` before creating or pushing a git tag.**
  - Move or summarize the `## [Unreleased]` changes under a new version heading (e.g. `## [v0.1.0] - YYYY-MM-DD`) following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
  - Ensure all notable additions, changes, and fixes since the previous tag are documented.
- Run `cargo test --workspace` and verify all tests pass before committing or tagging.
- Use the pinned Rust toolchain (`1.100.0` in `rust-toolchain.toml`).
