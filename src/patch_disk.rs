//! Patch the Resource Monitor disk space display.
//!
//! Three files are touched:
//!
//! - `panel/containers.js`: `DiskContainerSpace` gains a secondary label for
//!   live disk activity, plus styled unit labels.
//! - `services/refreshers.js`: the disk-space row renders free GB coloured
//!   against the filesystem's total capacity, with the live IO busy percentage
//!   as the secondary value; disk-space, activity, and colour helpers are
//!   injected here.
//! - `extension.js`: disk-space rows are keyed by mount point.
//!
//! Every edit is version-tolerant: known older patched forms are migrated in
//! place, so re-running the patcher across revisions converges instead of
//! failing. The colour math mirrors [`crate::gradient_colors`], which owns the
//! tested Rust definition of the same gradient.

mod js_edit;
mod migrate;
mod patch_ops;
mod run;
mod snippets;
#[cfg(test)]
mod tests;
mod text;

pub use run::run;
