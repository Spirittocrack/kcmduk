// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Presentation only: never add ANSI sequences to JSON or saved artifacts.
use dialoguer::theme::Theme;
use std::{fmt, io::IsTerminal};

mod _0_implementation;
#[cfg(test)]
pub use _0_implementation::highlight;

pub use _0_implementation::{path, stderr, stdout, MenuTheme};
