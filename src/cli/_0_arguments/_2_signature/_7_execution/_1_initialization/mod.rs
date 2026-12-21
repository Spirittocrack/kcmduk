// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use super::*;
use std::time::Duration;
use svm_replay_engine::shared::{
    historical::{self, InitializationRequest, OrcaRoundTrip, SessionHydration},
    runtime::{CancellationToken, ExecutionBudget},
    sources::CompositeSource,
};
use svm_replay_protocol::WhatIf;
mod _0_implementation;
pub(super) use _0_implementation::run;

pub(super) enum Payload {
    Single(WhatIf),
    Batch(Vec<WhatIf>),
    RoundTrip(OrcaRoundTrip),
}
