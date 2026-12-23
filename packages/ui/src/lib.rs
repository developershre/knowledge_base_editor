//! This crate contains all shared UI for the workspace.

use dioxus::prelude::*;

pub mod components;
pub mod icons;

/// Compiled Tailwind CSS + shadcn/ui theme tokens shared across all workspace packages.
pub const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod hero;
pub use hero::Hero;

mod navbar;
pub use navbar::Navbar;
