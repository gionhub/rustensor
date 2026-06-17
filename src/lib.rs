//! rustensor
//!
//! Small Rust-native checkpoint format for storing model metadata and tensor
//! weights in a single verifiable `.rten` file.
//!
//! This crate does not train models, does not run inference and does not aim
//! to replace ONNX, GGUF or SafeTensors.

pub mod error;
pub mod format;

pub use crate::error::{Result, RustensorError};
pub use crate::format::RtenHeader;

pub const CRATE_NAME: &str = "rustensor";

pub fn crate_name() -> &'static str {
    CRATE_NAME
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_is_rustensor() {
        assert_eq!(crate_name(), "rustensor");
    }
}
