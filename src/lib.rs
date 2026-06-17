//! rustensor
//!
//! Small Rust-native checkpoint format for storing model metadata and tensor
//! weights in a single verifiable .rten file.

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
