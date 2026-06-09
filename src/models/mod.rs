//! Typed request/response models for every Robinhood endpoint.
//!
//! Numeric values that Robinhood serializes as strings (prices, ratios,
//! quantities) are preserved as `String`. Every struct carries a flattened
//! `extra: serde_json::Map` catch-all so newly added / undocumented fields are
//! never lost and deserialization stays forward-compatible.

pub mod account;
pub mod auth;
pub mod common;
pub mod crypto;
pub mod futures;
pub mod markets;
pub mod options;
pub mod orders;
pub mod profiles;
pub mod recurring;
pub mod stocks;

pub use account::*;
pub use auth::*;
pub use common::*;
pub use crypto::*;
pub use futures::*;
pub use markets::*;
pub use options::*;
pub use orders::*;
pub use profiles::*;
pub use recurring::*;
pub use stocks::*;
