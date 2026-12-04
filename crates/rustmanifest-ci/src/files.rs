// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Filesystem helpers and reversible commenting of generated references.

use std::{fs, path::Path};

use masterror::{AppResult, ResultExt as _};

use crate::error::CiError;

/// Writes a new file, refusing to overwrite an existing one without `force`.
///
/// # Errors
///
/// Returns an error when the file already exists without `force`, or when a
/// directory or file cannot be written.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::write_new;
///
/// # let dir = tempfile::tempdir().unwrap();
/// let path = dir.path().join("ci.yml");
/// write_new(&path, "name: CI\n", false).unwrap();
/// assert!(write_new(&path, "name: other\n", false).is_err());
/// ```
pub fn write_new(path: &Path, content: &str, force: bool) -> AppResult<()> {
    if path.exists() && !force {
        return Err(CiError::AlreadyExists {
            path: path.to_path_buf()
        }
        .into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context(format!("creating directory {}", parent.display()))?;
    }
    fs::write(path, content).context(format!("writing {}", path.display()))
}

/// Reads a UTF-8 file into a string.
///
/// # Errors
///
/// Returns an error when the file is missing, unreadable, or not valid UTF-8.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::{read, write_new};
///
/// # let dir = tempfile::tempdir().unwrap();
/// let path = dir.path().join("ci.yml");
/// write_new(&path, "name: CI\n", false).unwrap();
/// assert_eq!(read(&path).unwrap(), "name: CI\n");
/// ```
pub fn read(path: &Path) -> AppResult<String> {
    fs::read_to_string(path).context(format!("reading {}", path.display()))
}

/// Overwrites a file that is known to exist.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::{read, write_existing, write_new};
///
/// # let dir = tempfile::tempdir().unwrap();
/// let path = dir.path().join("ci.yml");
/// write_new(&path, "a\n", false).unwrap();
/// write_existing(&path, "b\n").unwrap();
/// assert_eq!(read(&path).unwrap(), "b\n");
/// ```
pub fn write_existing(path: &Path, content: &str) -> AppResult<()> {
    fs::write(path, content).context(format!("writing {}", path.display()))
}

/// Reports whether the line containing `marker` is currently active.
///
/// Returns `None` when no such line exists. A line prefixed with `# ` counts
/// as disabled.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::is_enabled;
///
/// let text = "jobs:\n  fmt: {}\n  # clippy: {}\n";
/// assert_eq!(is_enabled(text, "fmt:"), Some(true));
/// assert_eq!(is_enabled(text, "clippy:"), Some(false));
/// assert_eq!(is_enabled(text, "test:"), None);
/// ```
#[must_use]
pub fn is_enabled(text: &str, marker: &str) -> Option<bool> {
    text.lines()
        .find(|line| line.strip_prefix("# ").unwrap_or(line).contains(marker))
        .map(|line| !line.trim_start().starts_with('#'))
}

/// Comments or uncomments a single line containing `marker`.
///
/// Returns `None` when no such line exists.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::toggle_line;
///
/// let text = "  - local: 'jobs/fmt.yml'\n";
/// let off = toggle_line(text, "jobs/fmt.yml", false).unwrap();
/// assert_eq!(off, "#   - local: 'jobs/fmt.yml'\n");
/// assert_eq!(toggle_line(&off, "jobs/fmt.yml", true).unwrap(), text);
/// ```
#[must_use]
pub fn toggle_line(text: &str, marker: &str, enable: bool) -> Option<String> {
    let mut result = String::with_capacity(text.len() + 2);
    let mut found = false;
    for line in text.lines() {
        let plain = line.strip_prefix("# ").unwrap_or(line);
        if !found && plain.contains(marker) {
            let rendered = if enable {
                plain.to_owned()
            } else {
                format!("# {plain}")
            };
            result.push_str(&rendered);
            result.push('\n');
            found = true;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    found.then_some(result)
}

/// Comments or uncomments an indented block starting with `marker`.
///
/// The block ends at the first following line indented by less than four
/// spaces. Returns `None` when the starting line does not exist.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::files::toggle_block;
///
/// let text = "jobs:\n  fmt:\n    uses: ./_fmt.yml\n  clippy:\n    uses: ./_clippy.yml\n";
/// let off = toggle_block(text, "  fmt:", false).unwrap();
/// assert!(off.contains("#   fmt:\n#     uses: ./_fmt.yml\n"));
/// assert!(!off.contains("#   clippy:"));
/// assert_eq!(toggle_block(&off, "  fmt:", true).unwrap(), text);
/// ```
#[must_use]
pub fn toggle_block(text: &str, marker: &str, enable: bool) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.strip_prefix("# ").unwrap_or(line).trim_end() == marker)?;
    let mut end = start + 1;
    while end < lines.len() {
        let plain = lines[end].strip_prefix("# ").unwrap_or(lines[end]);
        if plain.trim().is_empty() || plain.len() - plain.trim_start().len() < 4 {
            break;
        }
        end += 1;
    }
    let mut result = String::with_capacity(text.len() + 8);
    for (index, line) in lines.iter().enumerate() {
        let part = if index >= start && index < end && !enable {
            if line.starts_with("# ") {
                line.to_string()
            } else {
                format!("# {line}")
            }
        } else if index >= start && index < end {
            line.strip_prefix("# ").unwrap_or(line).to_owned()
        } else {
            line.to_string()
        };
        result.push_str(&part);
        result.push('\n');
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{is_enabled, toggle_block, toggle_line, write_new};

    #[test]
    fn line_toggle_is_reversible() {
        let original = "include:\n  - local: 'jobs/fmt.yml'\n  - local: 'jobs/test.yml'\n";
        let disabled = toggle_line(original, "jobs/fmt.yml", false).unwrap();
        assert_eq!(
            disabled,
            "include:\n#   - local: 'jobs/fmt.yml'\n  - local: 'jobs/test.yml'\n"
        );
        assert_eq!(
            toggle_line(&disabled, "jobs/fmt.yml", true).unwrap(),
            original
        );
    }

    #[test]
    fn block_toggle_leaves_other_jobs_untouched() {
        let original = "jobs:\n  fmt:\n    uses: ./_fmt.yml\n  test:\n    uses: ./_test.yml\n";
        let disabled = toggle_block(original, "  fmt:", false).unwrap();
        assert!(disabled.contains("#   fmt:\n#     uses: ./_fmt.yml\n"));
        assert!(disabled.contains("  test:\n    uses: ./_test.yml\n"));
        assert_eq!(toggle_block(&disabled, "  fmt:", true).unwrap(), original);
    }

    #[test]
    fn missing_marker_is_reported() {
        assert!(toggle_line("jobs:\n", "fmt", false).is_none());
        assert!(toggle_block("jobs:\n", "  fmt:", false).is_none());
        assert_eq!(is_enabled("jobs:\n", "fmt"), None);
    }

    #[test]
    fn repeated_toggle_is_idempotent() {
        let original = "  fmt:\n    uses: ./_fmt.yml\n";
        let once = toggle_block(original, "  fmt:", false).unwrap();
        let twice = toggle_block(&once, "  fmt:", false).unwrap();
        assert_eq!(once, twice);
        let on = toggle_block(original, "  fmt:", true).unwrap();
        assert_eq!(on, original);
    }

    #[test]
    fn path_without_parent_is_reported_as_write_error() {
        assert!(write_new(Path::new(""), "x", true).is_err());
    }
}
