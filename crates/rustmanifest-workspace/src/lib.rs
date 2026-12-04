// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Cargo workspace discovery, publishability, and dependency order.
//!
//! Provides a reusable model for inspecting any Cargo workspace: discover
//! member crates, determine publishability, and compute a deterministic
//! dependency-first publish order.

pub mod discover;
pub mod order;

pub use discover::{WorkspaceCrate, discover};
pub use order::publish_order;
