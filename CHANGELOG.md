# Changelog

## 0.1.0 - Phase 02

### Added

- `serde` with derive support for checkpoint data structures.
- `ModelMetadata` with required model fields, optional descriptive fields and deterministic `BTreeMap` extra metadata.
- `TensorDType::F32` and `TensorData::F32(Vec<f32>)`.
- `WeightLayer` with validation for layer name, shape, element count, tensor length and finite F32 values.
- `ModelCheckpoint` with metadata, layers, duplicate-name validation and maximum layer count validation.
- 15 checkpoint model tests.

### Changed

- Public crate exports now include checkpoint model types and constants.
- `RustensorError` now includes semantic errors for invalid metadata, layers, tensor shapes and tensor data.

### Scope

- This phase only defines and validates the checkpoint model in memory.
- This phase does not implement `.rten` file writing, `.rten` file reading, payload serialization or SHA-256 integrity.

## 0.1.0 - Phase 01

### Added

- Initial `.rten` fixed header layout.
- RTEN magic bytes.
- Format version constant.
- Reserved flags field.
- Payload length field.
- Checksum field stored in the header.
- `RtenHeader` model.
- `RtenHeader::new()`.
- Header encoding support.
- Header decoding support.
- Defensive format errors.
- Header round-trip tests.
- Validation tests for invalid magic bytes, unsupported versions, non-zero flags and oversized payloads.

### Notes

- Phase 01 does not implement payload serialization yet.
- Phase 01 does not write or read `.rten` files yet.
- Phase 01 does not calculate SHA-256 yet.
- Phase 01 intentionally uses no external dependencies.

## 0.1.0 - Phase 00

### Added

- Initial Rust crate structure.
- Base README.
- Initial project documentation.
- Dual MIT OR Apache-2.0 license.
- Minimal public crate API.
- Smoke tests.
- Local Git identity verification step.
