// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use super::*;

mod _0_implementation;

pub use _0_implementation::{
    fixture_capabilities, resolve, resolve_binding, resolve_capture, validate_worker_binding,
};

#[cfg(test)]
mod tests;
