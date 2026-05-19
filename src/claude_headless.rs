//! Helpers for sandboxing headless `claude -p` invocations.
//!
//! When an app shells out to [Claude Code](https://claude.com/claude-code)
//! for one-shot analysis or content generation (no interactive tool use),
//! every tool can and should be disallowed via `--disallowedTools`. The
//! CLI then has no path to read, write, execute, or browse — it just
//! consumes the prompt over stdin and emits text on stdout.

/// Every named tool Claude Code exposes, as of late 2025 / early 2026.
///
/// Passed via `--disallowedTools <comma-joined>` to forbid all tool use
/// during a headless prompt.
///
/// **Update when Anthropic ships a new tool.** Failing to add a new tool
/// here means a headless call could (in principle) invoke that tool
/// against the user's machine — the whole point of disallow-all is to
/// keep the headless surface text-in / text-out.
pub const DISALLOW_ALL_TOOLS: &[&str] = &[
    "Bash",
    "Read",
    "Write",
    "Edit",
    "Glob",
    "Grep",
    "NotebookEdit",
    "TodoWrite",
    "WebFetch",
    "WebSearch",
    "Task",
    "Skill",
    "Agent",
];

/// Comma-joined value for the `--disallowedTools` CLI flag.
///
/// ```
/// use lloom_guards::disallow_all_tools_arg;
/// let arg = disallow_all_tools_arg();
/// assert!(arg.starts_with("Bash"));
/// assert!(arg.contains(",WebFetch,"));
/// ```
pub fn disallow_all_tools_arg() -> String {
    DISALLOW_ALL_TOOLS.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_arg_matches_lloom_legacy_string() {
        // Pins the exact value Lloom previously hardcoded in
        // services/headless.rs. Reordering or extending the list will
        // change this string; that's intentional — any consumer pinned
        // to the old value will fail loudly and review the new surface.
        assert_eq!(
            disallow_all_tools_arg(),
            "Bash,Read,Write,Edit,Glob,Grep,NotebookEdit,TodoWrite,WebFetch,WebSearch,Task,Skill,Agent"
        );
    }

    #[test]
    fn list_has_no_duplicates() {
        let mut copy: Vec<&&str> = DISALLOW_ALL_TOOLS.iter().collect();
        copy.sort();
        let before = copy.len();
        copy.dedup();
        assert_eq!(copy.len(), before, "DISALLOW_ALL_TOOLS contains duplicates");
    }

    #[test]
    fn list_is_nonempty() {
        assert!(!DISALLOW_ALL_TOOLS.is_empty());
    }
}
