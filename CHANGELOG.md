# Changelog

## 0.1.0 - Phase 04

### Added

- Added SHA-256 payload integrity verification.
- Added checksum writing in `.rten` headers.
- Added checksum verification during checkpoint loading.
- Added manual SHA-256 hex formatting without external `hex` dependency.
- Added constant-time style checksum comparison without external dependency.
- Added corruption and truncation tests for `.rten` files.

### Changed

- Replaced the Phase 03 reserved zero checksum with a real SHA-256 checksum over the serialized payload.
- Updated checkpoint I/O tests to expect defensive integrity verification before payload decoding.

### Security

- Documented that SHA-256 detects accidental corruption or unintended modification.
- Documented that SHA-256 is not a digital signature and does not prove file authenticity.

## 0.1.0 - Phase 03

### Added

- `save_checkpoint` public API.
- `load_checkpoint` public API.
- `postcard` dependency with `use-std` feature.
- Postcard-based payload serialization.
- Defensive `.rten` file reader.
- Payload length validation against the real file size.
- Reserved checksum zero validation for Phase 03.
- Round-trip checkpoint I/O tests.
- Reader error tests for truncated files, invalid magic bytes, unsupported versions, invalid flags, mismatched payload length, invalid payload codec and non-zero reserved checksum.
- Header test confirming that Phase 03 writes RTEN files with a zero reserved checksum.

### Scope

- This phase implements `.rten` file writing and reading with a reserved zero checksum.
- This phase does not implement SHA-256 integrity yet.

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

