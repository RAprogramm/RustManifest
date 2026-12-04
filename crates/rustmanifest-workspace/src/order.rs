// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Topological publish ordering for workspace crates.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use masterror::{AppError, AppResult};

use super::WorkspaceCrate;

/// Returns publishable crates in dependency-first topological order.
///
/// Only crates with `publish == true` are included. Dependencies on
/// non-publishable or external crates are ignored for ordering. The order is
/// deterministic: when multiple crates are ready, they are emitted in lexical
/// name order.
///
/// # Errors
///
/// Returns an error when publishable workspace crates form a dependency cycle.
pub fn publish_order(crates: &[WorkspaceCrate]) -> AppResult<Vec<&WorkspaceCrate>> {
    let publishable: Vec<&WorkspaceCrate> = crates.iter().filter(|c| c.publish).collect();
    let names: BTreeSet<&str> = publishable.iter().map(|c| c.name.as_str()).collect();
    let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for c in &publishable {
        indegree.entry(c.name.as_str()).or_insert(0);
        dependents.entry(c.name.as_str()).or_default();
    }
    for c in &publishable {
        for dep in &c.deps {
            if !names.contains(dep.as_str()) {
                continue;
            }
            dependents
                .entry(dep.as_str())
                .or_default()
                .insert(c.name.as_str());
            *indegree.entry(c.name.as_str()).or_insert(0) += 1;
        }
    }
    let mut ready: VecDeque<&str> = indegree
        .iter()
        .filter(|(_, deg)| **deg == 0)
        .map(|(name, _)| *name)
        .collect();
    let mut out = Vec::with_capacity(publishable.len());
    while let Some(name) = ready.pop_front() {
        if let Some(c) = publishable.iter().find(|c| c.name == name) {
            out.push(*c);
        }
        if let Some(next) = dependents.get(name) {
            for dep_name in next {
                if let Some(deg) = indegree.get_mut(dep_name) {
                    *deg -= 1;
                    if *deg == 0 {
                        insert_sorted(&mut ready, dep_name);
                    }
                }
            }
        }
    }
    if out.len() != publishable.len() {
        let mut cycle: Vec<&str> = indegree
            .iter()
            .filter(|(_, deg)| **deg > 0)
            .map(|(name, _)| *name)
            .collect();
        cycle.sort_unstable();
        return Err(AppError::bad_request(format!(
            "publish dependency cycle among workspace crates: {}",
            cycle.join(", ")
        )));
    }
    Ok(out)
}

fn insert_sorted<'a>(ready: &mut VecDeque<&'a str>, name: &'a str) {
    let pos = ready.iter().position(|n| *n > name).unwrap_or(ready.len());
    ready.insert(pos, name);
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::publish_order;
    use crate::WorkspaceCrate;

    fn krate(name: &str, publish: bool, deps: &[&str]) -> WorkspaceCrate {
        WorkspaceCrate {
            name: name.to_owned(),
            path: PathBuf::from(name),
            publish,
            deps: deps.iter().map(|d| (*d).to_owned()).collect()
        }
    }

    #[test]
    fn orders_dependencies_before_dependents() {
        let crates = vec![
            krate("app", true, &["lib"]),
            krate("core", true, &[]),
            krate("lib", true, &["core"]),
        ];
        let order = publish_order(&crates).unwrap();
        let names: Vec<&str> = order.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["core", "lib", "app"]);
    }

    #[test]
    fn ignores_non_publishable_and_detects_cycles() {
        let crates = vec![krate("a", true, &["b"]), krate("b", false, &[])];
        let names: Vec<&str> = publish_order(&crates)
            .unwrap()
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, vec!["a"]);
        let cycle = vec![krate("a", true, &["b"]), krate("b", true, &["a"])];
        assert!(publish_order(&cycle).is_err());
    }
}
