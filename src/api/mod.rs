//! The endpoint methods, implemented as inherent `impl Client` blocks split by
//! domain (mirrors the modules of `robin_stocks/robinhood`).

mod account;
mod authentication;
mod crypto;
mod futures;
pub(crate) mod helper;
mod markets;
mod options;
mod orders;
mod profiles;
mod recurring;
mod stocks;

#[cfg(feature = "export")]
mod export;

pub use futures::{calculate_total_futures_pnl, extract_futures_pnl};
