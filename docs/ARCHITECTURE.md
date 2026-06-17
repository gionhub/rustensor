# Architecture - rustensor

## Purpose

rustensor is intended to be a small Rust-native checkpoint format.

The project will evolve phase by phase. In Phase 00, only the base crate
structure is created.

## Scope

The crate is planned as a library crate, not as a framework.

It will not include training, inference, HTTP, database access, GPU support or
cryptographic authenticity in version 0.1.0.

## Planned internal direction

Future phases will introduce:

- RTEN binary identity.
- Checkpoint metadata.
- Tensor weight representation.
- Read and write support.
- Integrity verification.
