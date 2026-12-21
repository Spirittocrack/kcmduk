// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use crate::shared::{
    dependencies::{summarize_semantic_transaction, SemanticTransaction},
    history::address,
    instructions,
};
use serde_json::Value;
use svm_replay_protocol::{Digest, Error, HistoricalRequest};
mod _0_analyze;
use _0_analyze as analyze;

pub use analyze::{analyze, Analysis};
