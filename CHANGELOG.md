# Changelog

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
