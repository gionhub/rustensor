# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0] - 2026-06-18

### Added

- Added initial Rust library crate structure.
- Added dual MIT OR Apache-2.0 license files.
- Added fixed 48-byte RTEN header format.
- Added `RTEN` magic bytes.
- Added explicit format version, reserved flags, payload length and checksum fields.
- Added defensive RTEN header encoding and decoding.
- Added checkpoint metadata model.
- Added deterministic extra metadata storage.
- Added F32 tensor layer model.
- Added tensor shape and data length validation.
- Added top-level `ModelCheckpoint`.
- Added duplicate layer name validation.
- Added `.rten` checkpoint writer.
- Added `.rten` checkpoint reader.
- Added postcard payload serialization.
- Added SHA-256 payload checksum generation.
- Added SHA-256 payload checksum verification.
- Added manual SHA-256 hex formatting without an external `hex` crate.
- Added constant-time style checksum comparison without an external dependency.
- Added corruption and truncation tests.
- Added public README documentation for Phase 05.
- Added public documentation scope for architecture, crate flow and reviewer guidance.
- Added executable examples for saving and loading checkpoints.
- Added GitHub Actions CI for formatting, check, Clippy, tests, docs and examples.
- Added local QA command set including `cargo doc --no-deps`.

### Changed

- Updated README status and scope from Phase 05 to Phase 06 for crates.io preparation.
- Updated README badges to reflect Phase 06 crates.io preparation.
- Updated README project structure to reflect the current Phase 06 release candidate layout.
- Updated README test coverage to keep the official accumulated total of 54 tests through Phase 06.
- Updated README to document RTEN file layout in English and Spanish.
- Updated README to document basic usage in English and Spanish.
- Updated README to explain integrity verification flow in English and Spanish.
- Updated README to document project limitations in English and Spanish.
- Updated README release checklist to point toward Phase 06.

### Notes

- Internal development phases were used to build the crate incrementally.
- The public release is identified by SemVer version `0.1.0`.
- Phase 05 does not add a new core file-format capability.
- Phase 05 consolidates evidence, documentation, examples, QA and CI for public review.
- rustensor remains a small Rust-native checkpoint format.
- rustensor does not train models, run inference, implement autograd, replace ONNX, replace GGUF or replace SafeTensors.
- SHA-256 verification detects accidental corruption but does not prove authenticity.
- HMAC, signatures and authenticity mechanisms remain outside the scope of `0.1.0`.

