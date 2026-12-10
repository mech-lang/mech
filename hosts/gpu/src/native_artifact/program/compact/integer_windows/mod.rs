//! Checked private collection windows for word-wide signed integers.
mod kernel;
mod proof;

pub(super) use kernel::define;
pub(super) use proof::Window;
