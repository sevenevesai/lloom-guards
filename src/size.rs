//! Size limits for filesystem I/O.

/// Maximum bytes accepted for a text file read or write — 2 MB.
///
/// Generous for hand-edited markdown / JSON / YAML config files and tight
/// enough that a runaway file can't lock up the caller or saturate an IPC
/// channel. Used as the standard limit by [`check_size`] across config-area
/// CRUD.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Maximum bytes accepted for an image file read — 10 MB.
///
/// Covers typical screenshots and icons without allowing a multi-hundred-
/// megabyte raw photograph to be embedded in an IPC payload.
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

/// Reject if `actual > max`. Error message reports both sizes as megabytes
/// rounded to one decimal, prefixed with `kind` for context.
///
/// `kind` is the noun used in the error message — typically `"File"`,
/// `"Image"`, `"Content"`, etc.
///
/// ```
/// use lloom_guards::{check_size, MAX_FILE_BYTES};
/// assert!(check_size(1_000, MAX_FILE_BYTES, "File").is_ok());
/// assert!(check_size(MAX_FILE_BYTES + 1, MAX_FILE_BYTES, "File").is_err());
/// ```
pub fn check_size(actual: u64, max: u64, kind: &str) -> Result<(), String> {
    if actual > max {
        return Err(format!(
            "{} too large ({:.1} MB). Maximum is {:.1} MB.",
            kind,
            actual as f64 / 1_048_576.0,
            max as f64 / 1_048_576.0,
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_limit_passes() {
        assert!(check_size(0, MAX_FILE_BYTES, "File").is_ok());
        assert!(check_size(MAX_FILE_BYTES - 1, MAX_FILE_BYTES, "File").is_ok());
    }

    #[test]
    fn equal_to_limit_passes() {
        // Boundary: equal is allowed, strictly-greater is not.
        assert!(check_size(MAX_FILE_BYTES, MAX_FILE_BYTES, "File").is_ok());
    }

    #[test]
    fn over_limit_fails_with_megabyte_message() {
        let err = check_size(MAX_FILE_BYTES + 1, MAX_FILE_BYTES, "File").unwrap_err();
        assert!(err.contains("File"));
        assert!(err.contains("2.0 MB"));
    }

    #[test]
    fn kind_prefix_is_used_verbatim() {
        let err = check_size(MAX_IMAGE_BYTES + 1, MAX_IMAGE_BYTES, "Image").unwrap_err();
        assert!(err.starts_with("Image"));
        assert!(err.contains("10.0 MB"));
    }
}
