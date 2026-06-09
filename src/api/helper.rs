//! Id-resolution helpers ported from `helper.py` (`id_for_stock`, `id_for_chain`,
//! `id_for_group`, `id_for_option`). These each make a network request.

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{Instrument, OptionChain, OptionInstrument};
use crate::urls::{chains_url, indexes_url, instruments_url, option_instruments_url};
use crate::util::normalize_symbol;

/// Index-option underlyings, which resolve through `/indexes/` instead of
/// `/instruments/` and carry multiple `tradable_chain_ids`.
const INDEX_OPT_SYMBOLS: &[&str] = &["SPX", "NDX", "VIX", "RUT", "XSP"];

impl Client {
    /// Returns the instrument (or index) id for a ticker.
    pub async fn id_for_stock(&self, symbol: &str) -> Result<String> {
        let symbol = normalize_symbol(symbol);
        let url = if INDEX_OPT_SYMBOLS.contains(&symbol.as_str()) {
            indexes_url()
        } else {
            instruments_url()
        };
        let instrument: Option<Instrument> =
            self.get_indexzero(&url, &[("symbol", &symbol)]).await?;
        instrument
            .map(|i| i.id)
            .ok_or_else(|| Error::not_found(format!("no instrument for symbol {symbol}")))
    }

    /// Returns the options chain id for a ticker.
    pub async fn id_for_chain(&self, symbol: &str) -> Result<String> {
        let symbol = normalize_symbol(symbol);
        let is_index = INDEX_OPT_SYMBOLS.contains(&symbol.as_str());
        let url = if is_index { indexes_url() } else { instruments_url() };
        let instrument: Instrument = self
            .get_indexzero(&url, &[("symbol", &symbol)])
            .await?
            .ok_or_else(|| Error::not_found(format!("no instrument for symbol {symbol}")))?;
        if is_index {
            // Indices expose several chains; pick the appropriate one (the
            // weekly/PM-settled chain is last for XSP, first for the rest).
            let mut ids = instrument.tradable_chain_ids;
            ids.sort();
            let chosen = if symbol == "XSP" { ids.pop() } else { ids.into_iter().next() };
            chosen.ok_or_else(|| Error::not_found(format!("no options chain for {symbol}")))
        } else {
            instrument
                .tradable_chain_id
                .ok_or_else(|| Error::not_found(format!("no options chain for {symbol}")))
        }
    }

    /// Returns the group id (first underlying instrument) for a stock ticker.
    pub async fn id_for_group(&self, symbol: &str) -> Result<String> {
        let chain_id = self.id_for_chain(symbol).await?;
        let chain: OptionChain = self.get_regular(&chains_url(&chain_id), &[]).await?;
        chain
            .underlying_instruments
            .into_iter()
            .next()
            .and_then(|u| u.id)
            .ok_or_else(|| Error::not_found(format!("no underlying instrument for {symbol}")))
    }

    /// Returns the id of a specific option contract.
    pub async fn id_for_option(
        &self,
        symbol: &str,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
    ) -> Result<String> {
        let symbol = normalize_symbol(symbol);
        let chain_id = self.id_for_chain(&symbol).await?;
        let payload = [
            ("chain_id", chain_id.as_str()),
            ("expiration_dates", expiration_date),
            ("strike_price", strike),
            ("type", option_type),
            ("state", "active"),
        ];
        let options: Vec<OptionInstrument> = self
            .get_paginated(&option_instruments_url(None), &payload)
            .await?;
        options
            .into_iter()
            .find(|o| o.expiration_date.as_deref() == Some(expiration_date))
            .map(|o| o.id)
            .ok_or_else(|| {
                Error::not_found(
                    "getting the option id failed; check the expiration date format or strike price",
                )
            })
    }
}
