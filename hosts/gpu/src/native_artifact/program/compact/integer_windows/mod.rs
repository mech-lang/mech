//! Checked private collection windows for word-wide signed integers.
mod fill;
mod kernel;
mod proof;

pub(super) use fill::Fill;
pub(super) use kernel::define;
pub(super) use proof::Window;
