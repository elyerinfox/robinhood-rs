//! # robinhood-rs
//!
//! A Rust port of the [`robin_stocks`](https://github.com/jmfernandes/robin_stocks)
//! Robinhood API. It provides an asynchronous [`Client`] (built on `reqwest` +
//! `tokio`) and an optional synchronous facade ([`blocking::Client`], enabled by
//! the default `blocking` feature). All endpoint responses are deserialized into
//! typed structs in [`models`].
//!
//! ```no_run
//! # async fn run() -> robinhood_rs::Result<()> {
//! use robinhood_rs::{Client, LoginOptions};
//!
//! let rh = Client::new();
//! rh.login(LoginOptions::new("user@example.com", "password")).await?;
//!
//! let quotes = rh.get_quotes(&["AAPL", "MSFT"]).await?;
//! for q in &quotes {
//!     println!("{:?} {:?}", q.symbol, q.last_trade_price);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Notes on parity with `robin_stocks`
//!
//! * State (login status, auth token) lives inside the [`Client`] rather than in
//!   process globals.
//! * Robinhood serializes many numbers as strings; those fields stay `String`.
//! * Functions that print warnings and return `None`/`[None]` in Python instead
//!   return a [`Result`] here.

#![cfg_attr(docsrs, feature(doc_cfg))]

#[macro_use]
mod macros;

mod api;
mod client;
pub mod error;
pub mod historicals;
pub mod models;
pub mod totp;
mod urls;
pub mod util;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking;

pub use api::{calculate_total_futures_pnl, extract_futures_pnl};
pub use client::{Client, ClientBuilder};
pub use error::{Error, Result};
pub use historicals::{Bounds, Interval, Span};
pub use models::*;
pub use totp::generate_totp;
pub use util::{inputs_to_set, round_price};
