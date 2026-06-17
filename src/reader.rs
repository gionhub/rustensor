use crate::checkpoint::ModelCheckpoint;
use crate::error::{Result, RustensorError};
use crate::format::{CHECKSUM_SIZE, HEADER_SIZE, RtenHeader};
use std::path::Path;

pub fn load_checkpoint(path: impl AsRef<Path>) -> Result<ModelCheckpoint> {
    let bytes = std::fs::read(path)?;

    if bytes.len() < HEADER_SIZE {
        return Err(RustensorError::InvalidHeader);
    }

    let header = RtenHeader::decode(&bytes[..HEADER_SIZE])?;

    // Phase 03: checksum is reserved and must be zero.
    // Phase 04 will replace this validation with SHA-256(payload).
    if header.checksum != [0u8; CHECKSUM_SIZE] {
        return Err(RustensorError::InvalidHeader);
    }

    let found_payload_length = (bytes.len() - HEADER_SIZE) as u64;

    if found_payload_length != header.payload_length {
        return Err(RustensorError::InvalidPayloadLength {
            expected: header.payload_length,
            found: found_payload_length,
        });
    }

    let payload = &bytes[HEADER_SIZE..];

    let checkpoint: ModelCheckpoint = postcard::from_bytes(payload)
        .map_err(|error| RustensorError::DecodeError(error.to_string()))?;

    checkpoint.validate()?;

    Ok(checkpoint)
}
