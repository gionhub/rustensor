use crate::checkpoint::ModelCheckpoint;
use crate::error::{Result, RustensorError};
use crate::format::{CHECKSUM_SIZE, HEADER_SIZE, MAX_PAYLOAD_SIZE, RtenHeader};
use std::path::Path;

pub fn save_checkpoint(path: impl AsRef<Path>, checkpoint: &ModelCheckpoint) -> Result<()> {
    checkpoint.validate()?;

    let payload = postcard::to_stdvec(checkpoint)
        .map_err(|error| RustensorError::EncodeError(error.to_string()))?;

    let payload_length = payload.len() as u64;

    if payload_length > MAX_PAYLOAD_SIZE {
        return Err(RustensorError::PayloadTooLarge {
            found: payload_length,
            max: MAX_PAYLOAD_SIZE,
        });
    }

    // Phase 03: checksum is reserved and must be zero.
    // Phase 04 will replace this value with SHA-256(payload).
    let checksum = [0u8; CHECKSUM_SIZE];
    let header = RtenHeader::new(payload_length, checksum)?;
    let header_bytes = header.encode()?;

    let mut file_bytes = Vec::with_capacity(HEADER_SIZE + payload.len());
    file_bytes.extend_from_slice(&header_bytes);
    file_bytes.extend_from_slice(&payload);

    std::fs::write(path, file_bytes)?;

    Ok(())
}
