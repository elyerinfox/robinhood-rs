//! `crypto.py` — crypto profile, positions, currency pairs, quotes, historicals.

use serde::Deserialize;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::historicals::{Bounds, Interval, Span, validate_crypto_historicals};
use crate::models::{CryptoAccount, CryptoPosition, CryptoQuote, CurrencyPair, Historical};
use crate::urls::{
    crypto_account_url, crypto_currency_pairs_url, crypto_historical_url, crypto_holdings_url,
    crypto_quote_url,
};
use crate::util::normalize_symbol;

#[derive(Deserialize)]
struct CryptoHistoricalsResponse {
    #[serde(default)]
    symbol: Option<String>,
    #[serde(default)]
    data_points: Vec<Historical>,
}

impl Client {
    /// The crypto sub-account profile.
    pub async fn load_crypto_profile(&self) -> Result<CryptoAccount> {
        require_login!(self);
        self.get_indexzero(&crypto_account_url(), &[])
            .await?
            .ok_or_else(|| Error::not_found("no crypto account returned"))
    }

    /// Crypto positions held by the account.
    pub async fn get_crypto_positions(&self) -> Result<Vec<CryptoPosition>> {
        require_login!(self);
        self.get_paginated(&crypto_holdings_url(), &[]).await
    }

    /// Open (non-zero) crypto positions for the account.
    pub async fn get_open_crypto_positions(&self) -> Result<Vec<CryptoPosition>> {
        require_login!(self);
        self.get_paginated(&crypto_holdings_url(), &[("nonzero", "true")]).await
    }

    /// All crypto currency pairs that can be traded.
    pub async fn get_crypto_currency_pairs(&self) -> Result<Vec<CurrencyPair>> {
        self.get_results(&crypto_currency_pairs_url(), &[]).await
    }

    /// Information about a single crypto currency by ticker (e.g. `"BTC"`).
    pub async fn get_crypto_info(&self, symbol: &str) -> Result<Option<CurrencyPair>> {
        let pairs = self.get_crypto_currency_pairs().await?;
        Ok(pairs.into_iter().find(|p| {
            p.asset_currency
                .as_ref()
                .and_then(|c| c.code.as_deref())
                == Some(symbol)
        }))
    }

    /// The Robinhood currency-pair id used to trade a crypto ticker.
    pub async fn get_crypto_id(&self, symbol: &str) -> Result<String> {
        self.get_crypto_info(symbol)
            .await?
            .and_then(|p| p.id)
            .ok_or_else(|| Error::not_found(format!("no crypto id for {symbol}")))
    }

    /// Crypto quote (ask/bid/high/low/open/mark) by ticker.
    pub async fn get_crypto_quote(&self, symbol: &str) -> Result<CryptoQuote> {
        require_login!(self);
        let id = self.get_crypto_id(symbol).await?;
        self.get_regular(&crypto_quote_url(&id), &[]).await
    }

    /// Crypto quote by currency-pair id.
    pub async fn get_crypto_quote_from_id(&self, id: &str) -> Result<CryptoQuote> {
        require_login!(self);
        self.get_regular(&crypto_quote_url(id), &[]).await
    }

    /// Historical crypto price buckets. Supports the finest interval
    /// ([`Interval::FifteenSecond`](crate::Interval::FifteenSecond)) and 24/7
    /// bounds ([`Bounds::TwentyFourSeven`](crate::Bounds::TwentyFourSeven)).
    pub async fn get_crypto_historicals(
        &self,
        symbol: &str,
        interval: Interval,
        span: Span,
        bounds: Bounds,
    ) -> Result<Vec<Historical>> {
        require_login!(self);
        validate_crypto_historicals(span, bounds)?;

        let symbol = normalize_symbol(symbol);
        let id = self.get_crypto_id(&symbol).await?;
        let resp: CryptoHistoricalsResponse = self
            .get_regular(
                &crypto_historical_url(&id),
                &[
                    ("interval", interval.as_str()),
                    ("span", span.as_str()),
                    ("bounds", bounds.as_str()),
                ],
            )
            .await?;
        let crypto_symbol = resp.symbol;
        let mut out = Vec::with_capacity(resp.data_points.len());
        for mut point in resp.data_points {
            point.symbol = crypto_symbol.clone();
            out.push(point);
        }
        Ok(out)
    }
}
