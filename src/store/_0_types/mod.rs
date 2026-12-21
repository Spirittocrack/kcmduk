// free signals: https://194-242-56-10.sslip.io/m/gh
use super::*;

mod _0_implementation;

pub use _0_implementation::{Result, StoreError, MAX_BLOB_BYTES, MAX_REQUEST_BYTES};

pub(super) use _0_implementation::{Command, Counts, Lease, MAX_INTEGER};
