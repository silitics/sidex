//! Typed attributes for API lifecycle and groups.
//!
//! The attributes are defined in
//! [`lib/api/schemas/attrs.sidex`](https://github.com/silitics/sidex/blob/main/crates/sidex-core/lib/api/schemas/attrs.sidex):
//!
//! - `#[deprecated(...)]`: The item is deprecated.
//! - `#[unstable(...)]`: The contract of the item may still change.
//! - `#[since(...)]`: The version that introduced the item.
//! - `#[group(...)]`: The definition belongs to a group declared in the bundle manifest.
//!
//! Code generators read the first three with [`stability_of`] and prepend the
//! results of [`render_group_prelude`] and [`render_doc_prelude`] to the
//! documentation they generate. The preludes are the same for all targets.
//!
//! The compiler calls [`assign_groups`] to record each definition's groups in
//! the IR. The command `sidex check` reports inconsistent lifecycles with
//! [`check`].

mod check;
mod generated;
mod groups;
mod stability;
mod version;

pub use crate::check::check;
pub use crate::generated::attrs as raw;
pub use crate::generated::attrs::DefDeprecated as Deprecated;
pub use crate::generated::attrs::DefSince as Since;
pub use crate::generated::attrs::DefUnstable as Unstable;
pub use crate::groups::assign_groups;
pub use crate::groups::render_group_prelude;
pub use crate::stability::Stability;
pub use crate::stability::render_doc_prelude;
pub use crate::stability::stability_of;
