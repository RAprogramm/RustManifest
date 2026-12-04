// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Third-party actions pinned to the commit behind their latest release.
//!
//! Tags are mutable, so generated workflows reference the full commit SHA and
//! keep the version in a trailing comment. Dependabot reads that comment.

/// Checkout action, pinned to `v7.0.1`.
pub const CHECKOUT: &str = concat!(
    "actions/checkout@",
    "3d3c42e5aac5ba805825da76410c181273ba90b1",
    " # v7.0.1"
);

/// Rust build cache action, pinned to `v2.9.3`.
pub const RUST_CACHE: &str = concat!(
    "Swatinem/rust-cache@",
    "d1527c8f67ef9af357290475d4af4b0fab8f12e0",
    " # v2.9.3"
);

/// Cargo tool installer, pinned to `v2.90.13`.
pub const INSTALL: &str = concat!(
    "taiki-e/install-action@",
    "b581dad4aab2de49d9f6c9a8dfadeeef765c8960",
    " # v2.90.13"
);

/// Security audit action, pinned to `v2.0.0`.
pub const AUDIT: &str = concat!(
    "rustsec/audit-check@",
    "69366f33c96575abad1ee0dba8212993eecbe998",
    " # v2.0.0"
);

/// Coverage upload action, pinned to `v7.1.1`.
pub const CODECOV: &str = concat!(
    "codecov/codecov-action@",
    "303a32d7a59b442fa8d48b6a1cc6825c09c847a5",
    " # v7.1.1"
);

/// Returns the SHA and version comment of a pinned action reference.
///
/// Returns `None` when the reference does not follow the expected shape.
///
/// # Example
///
/// ```
/// use rustmanifest_ci::actions::{CHECKOUT, parts};
///
/// let (sha, version) = parts(CHECKOUT).unwrap();
/// assert_eq!(sha.len(), 40);
/// assert_eq!(version, "v7.0.1");
/// ```
#[must_use]
pub fn parts(reference: &str) -> Option<(&str, &str)> {
    let (slug, rest) = reference.split_once('@')?;
    if slug.is_empty() {
        return None;
    }
    let (sha, version) = rest.split_once(" # ")?;
    if sha.len() != 40 || !sha.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    Some((sha, version))
}

#[cfg(test)]
mod tests {
    use super::{AUDIT, CHECKOUT, CODECOV, INSTALL, RUST_CACHE, parts};

    #[test]
    fn every_action_is_pinned_to_a_full_sha() {
        for reference in [CHECKOUT, RUST_CACHE, INSTALL, AUDIT, CODECOV] {
            let (sha, version) = parts(reference).unwrap();
            assert!(version.starts_with('v'));
            assert!(sha.chars().all(|ch| ch.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn malformed_references_are_rejected() {
        assert!(parts("actions/checkout@v7.0.1").is_none());
        assert!(parts("actions/checkout@abc # v1").is_none());
        assert!(parts("@3d3c42e5aac5ba805825da76410c181273ba90b1 # v1").is_none());
    }
}
