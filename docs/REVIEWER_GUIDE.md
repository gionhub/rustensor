# Reviewer Guide - rustensor

## Phase 00 review checklist

A reviewer should confirm that:

- The project is a Rust library crate.
- Cargo metadata is present.
- README explains the project honestly.
- CHANGELOG starts at version 0.1.0.
- MIT and Apache-2.0 license files exist.
- Base docs exist under docs/.
- No future phase functionality has been implemented.
- The repository remains small and easy to inspect.

## Commands

    cargo fmt --check
    cargo check
    cargo clippy -- -D warnings
    cargo test
