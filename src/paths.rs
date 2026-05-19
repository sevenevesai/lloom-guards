//! Path-traversal guards.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Join `rel` onto `base`, rejecting `..`, absolute paths, and other
/// non-normal components (root, prefix, current-dir).
///
/// No filesystem I/O. Suitable when the caller controls `base` (e.g. an
/// app-managed scope directory) and needs to be sure a caller-supplied
/// relative path stays inside it without canonicalizing first.
///
/// ```
/// use std::path::Path;
/// use lloom_guards::area_path;
/// assert!(area_path(Path::new("/tmp/cfg"), "rule.md").is_ok());
/// assert!(area_path(Path::new("/tmp/cfg"), "../etc/shadow").is_err());
/// assert!(area_path(Path::new("/tmp/cfg"), "/abs/path").is_err());
/// assert!(area_path(Path::new("/tmp/cfg"), "").is_err());
/// ```
pub fn area_path(base: &Path, rel: &str) -> Result<PathBuf, String> {
    if rel.is_empty() {
        return Err("Relative path is empty".into());
    }
    let rel_path = PathBuf::from(rel);
    for c in rel_path.components() {
        if !matches!(c, Component::Normal(_)) {
            return Err("Invalid relative path".into());
        }
    }
    Ok(base.join(rel_path))
}

/// Canonicalize `child` and ensure it is under canonicalized `root`.
///
/// Both paths must exist on disk. Returns the canonical form of `child`.
/// Use this for an existing file or directory being read, renamed, deleted,
/// or otherwise touched in place.
pub fn validate_within_root(root: &str, child: &str) -> Result<PathBuf, String> {
    let root_canon = fs::canonicalize(root).map_err(|e| format!("Invalid root path: {e}"))?;
    let child_canon = fs::canonicalize(child).map_err(|e| format!("Invalid path: {e}"))?;
    if !child_canon.starts_with(&root_canon) {
        return Err("Path is outside the project root".into());
    }
    Ok(child_canon)
}

/// Variant of [`validate_within_root`] for paths that don't exist yet
/// (creating a new file or directory).
///
/// Validates the parent path is under `root`, then returns
/// `<canonical parent>/<file_name>` — the child itself is not canonicalized
/// because it has no on-disk form yet.
pub fn validate_new_path_within_root(root: &str, child: &str) -> Result<PathBuf, String> {
    let root_canon = fs::canonicalize(root).map_err(|e| format!("Invalid root path: {e}"))?;
    let child_path = PathBuf::from(child);
    let parent = child_path
        .parent()
        .ok_or_else(|| "Invalid path: no parent".to_string())?;
    let parent_canon =
        fs::canonicalize(parent).map_err(|e| format!("Invalid parent path: {e}"))?;
    if !parent_canon.starts_with(&root_canon) {
        return Err("Path is outside the project root".into());
    }
    Ok(parent_canon.join(child_path.file_name().ok_or("Invalid file name")?))
}

/// Case-insensitive, separator-tolerant path comparison.
///
/// Uses [`std::path::Path::canonicalize`] when both paths exist; falls back
/// to a normalized string comparison (lowercase, trailing separator
/// stripped) when either path is missing. Useful for matching user-supplied
/// config directory strings against a known-canonical value on Windows,
/// where `~/.claude` and `C:\Users\…\.claude\` should compare equal.
pub fn same_path(a: &Path, b: &Path) -> bool {
    if let (Ok(ca), Ok(cb)) = (a.canonicalize(), b.canonicalize()) {
        return ca == cb;
    }
    let norm = |p: &Path| {
        p.to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_lowercase()
    };
    norm(a) == norm(b)
}

/// Canonicalize `child` and verify it matches or descends from one of the
/// `allowed_roots`.
///
/// Returns the canonical form of `child` on success. Roots that fail to
/// canonicalize are silently skipped, so a missing allowed root doesn't
/// abort the check — pass already-canonicalized paths if you need strict
/// matching.
pub fn validate_path_in_allowlist(
    child: &str,
    allowed_roots: &[&Path],
) -> Result<PathBuf, String> {
    let canon = fs::canonicalize(child).map_err(|e| format!("Invalid path: {e}"))?;
    for root in allowed_roots {
        if let Ok(root_canon) = fs::canonicalize(root) {
            if canon == root_canon || canon.starts_with(&root_canon) {
                return Ok(canon);
            }
        }
    }
    Err("Path is not in the allowed roots".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_path_rejects_traversal() {
        let base = Path::new("/tmp/cfg/rules");
        assert!(area_path(base, "../secrets.md").is_err());
        assert!(area_path(base, "/abs/path.md").is_err());
        assert!(area_path(base, "").is_err());
        assert!(area_path(base, "sub/rule.md").is_ok());
        assert!(area_path(base, "rule.md").is_ok());
    }

    #[test]
    fn area_path_rejects_current_dir_component() {
        let base = Path::new("/tmp/cfg/rules");
        // "./foo.md" includes a CurDir component, which is non-Normal.
        assert!(area_path(base, "./foo.md").is_err());
    }

    #[test]
    fn area_path_joins_correctly() {
        let base = Path::new("/tmp/cfg/rules");
        let joined = area_path(base, "sub/rule.md").unwrap();
        assert_eq!(joined, Path::new("/tmp/cfg/rules/sub/rule.md"));
    }

    #[test]
    fn validate_within_root_accepts_child_inside() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let child = root.join("a.txt");
        std::fs::write(&child, "").unwrap();
        assert!(validate_within_root(
            root.to_str().unwrap(),
            child.to_str().unwrap(),
        )
        .is_ok());
    }

    #[test]
    fn validate_within_root_rejects_sibling() {
        let tmp = tempfile::TempDir::new().unwrap();
        let inside = tmp.path().join("inside");
        let outside = tmp.path().join("outside");
        std::fs::create_dir(&inside).unwrap();
        std::fs::create_dir(&outside).unwrap();
        assert!(validate_within_root(
            inside.to_str().unwrap(),
            outside.to_str().unwrap(),
        )
        .is_err());
    }

    #[test]
    fn validate_within_root_rejects_missing_path() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let missing = root.join("does-not-exist.txt");
        assert!(validate_within_root(
            root.to_str().unwrap(),
            missing.to_str().unwrap(),
        )
        .is_err());
    }

    #[test]
    fn validate_new_path_accepts_unborn_child() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let new_file = root.join("does-not-exist.txt");
        assert!(validate_new_path_within_root(
            root.to_str().unwrap(),
            new_file.to_str().unwrap(),
        )
        .is_ok());
    }

    #[test]
    fn validate_new_path_rejects_outside_parent() {
        let tmp = tempfile::TempDir::new().unwrap();
        let inside = tmp.path().join("inside");
        std::fs::create_dir(&inside).unwrap();
        let sibling_root = tmp.path().join("outside");
        std::fs::create_dir(&sibling_root).unwrap();
        let outside_file = sibling_root.join("new.txt");
        assert!(validate_new_path_within_root(
            inside.to_str().unwrap(),
            outside_file.to_str().unwrap(),
        )
        .is_err());
    }

    #[test]
    fn same_path_canonicalizes_existing() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        assert!(same_path(root, root));
    }

    #[test]
    fn same_path_falls_back_to_normalized_compare() {
        // Both paths are missing → canonicalize fails → string compare.
        // Trailing separator + case difference.
        let a = Path::new("/no/such/path/Foo");
        let b = Path::new("/no/such/path/foo/");
        assert!(same_path(a, b));
    }

    #[test]
    fn same_path_rejects_different_paths() {
        let a = Path::new("/no/such/path/foo");
        let b = Path::new("/no/such/path/bar");
        assert!(!same_path(a, b));
    }

    #[test]
    fn allowlist_accepts_exact_root() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path().to_path_buf();
        assert!(validate_path_in_allowlist(
            root.to_str().unwrap(),
            &[root.as_path()],
        )
        .is_ok());
    }

    #[test]
    fn allowlist_accepts_descendant() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path().to_path_buf();
        let child = root.join("nested");
        std::fs::create_dir(&child).unwrap();
        assert!(validate_path_in_allowlist(
            child.to_str().unwrap(),
            &[root.as_path()],
        )
        .is_ok());
    }

    #[test]
    fn allowlist_rejects_unrelated() {
        let tmp = tempfile::TempDir::new().unwrap();
        let other_root = tmp.path().join("a");
        let outside = tmp.path().join("b");
        std::fs::create_dir(&other_root).unwrap();
        std::fs::create_dir(&outside).unwrap();
        assert!(validate_path_in_allowlist(
            outside.to_str().unwrap(),
            &[other_root.as_path()],
        )
        .is_err());
    }

    #[test]
    fn allowlist_skips_missing_roots() {
        // First root doesn't exist on disk — skipped silently. Second root
        // matches the child, so the call succeeds.
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path().to_path_buf();
        let missing = Path::new("/this/path/should/not/exist");
        assert!(validate_path_in_allowlist(
            root.to_str().unwrap(),
            &[missing, root.as_path()],
        )
        .is_ok());
    }
}
