//! Defensive guards extracted from the [Lloom](https://lloom.app) Tauri app.
//!
//! Three small modules, all `pub`:
//!
//! - [`paths`] — path-traversal protection: [`area_path`] for relative joins
//!   under a base, [`validate_within_root`] / [`validate_new_path_within_root`]
//!   for `canonicalize` + `starts_with` checks, [`same_path`] for tolerant
//!   path comparison, [`validate_path_in_allowlist`] for canonical-allowlist
//!   matching.
//! - [`size`] — [`MAX_FILE_BYTES`] (2 MB), [`MAX_IMAGE_BYTES`] (10 MB), and
//!   [`check_size`] for a consistent over-limit error.
//! - [`claude_headless`] — the `--disallowedTools` list used when spawning
//!   `claude -p` for AI-driven analysis or content generation. Forces every
//!   tool off so a headless prompt can only emit text.
//!
//! No network. No subprocess. No `unsafe`. The only I/O is
//! [`std::fs::canonicalize`] inside the path validators. See the crate
//! README for the trust framing.

pub mod claude_headless;
pub mod paths;
pub mod size;

pub use claude_headless::{disallow_all_tools_arg, DISALLOW_ALL_TOOLS};
pub use paths::{
    area_path, same_path, validate_new_path_within_root, validate_path_in_allowlist,
    validate_within_root,
};
pub use size::{check_size, MAX_FILE_BYTES, MAX_IMAGE_BYTES};
