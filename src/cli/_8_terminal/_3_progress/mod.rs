// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use super::*;

mod _0_implementation;
#[cfg(test)]
pub(super) use _0_implementation::{animate_progress, progress_end};

pub use _0_implementation::Progress;
