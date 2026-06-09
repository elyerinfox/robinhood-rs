//! `markets.py` — movers, market hours, currency pairs, tag categories.

use serde::Deserialize;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{CurrencyPair, Market, MarketHours, Quote, Sp500Mover};
use crate::urls::{
    currency_url, get_100_most_popular_url, market_category_url, market_hours_url, markets_url,
    movers_sp500_url, movers_top_url,
};

#[derive(Deserialize)]
struct TagResponse {
    #[serde(default)]
    instruments: Vec<String>,
}

impl Client {
    /// Top S&P 500 movers up or down for the day.
    pub async fn get_top_movers_sp500(&self, direction: &str) -> Result<Vec<Sp500Mover>> {
        let direction = direction.trim().to_lowercase();
        if direction != "up" && direction != "down" {
            return Err(Error::invalid("direction must be \"up\" or \"down\""));
        }
        self.get_paginated(&movers_sp500_url(), &[("direction", &direction)])
            .await
    }

    /// The Top 100 most popular stocks on Robinhood (as quotes).
    pub async fn get_top_100(&self) -> Result<Vec<Quote>> {
        self.quotes_for_tag(&get_100_most_popular_url()).await
    }

    /// The Top 20 movers on Robinhood (as quotes).
    pub async fn get_top_movers(&self) -> Result<Vec<Quote>> {
        self.quotes_for_tag(&movers_top_url()).await
    }

    /// All stock quotes that match a market tag/category (e.g. `"technology"`).
    pub async fn get_all_stocks_from_market_tag(&self, tag: &str) -> Result<Vec<Quote>> {
        let url = market_category_url(tag);
        self.quotes_for_tag(&url).await
    }

    /// Shared logic for tag/category/mover endpoints: fetch instrument urls,
    /// resolve symbols, then fetch quotes.
    async fn quotes_for_tag(&self, url: &str) -> Result<Vec<Quote>> {
        let tag: TagResponse = self.get_regular(url, &[]).await?;
        if tag.instruments.is_empty() {
            return Ok(Vec::new());
        }
        let mut symbols = Vec::with_capacity(tag.instruments.len());
        for instrument_url in &tag.instruments {
            symbols.push(self.get_symbol_by_url(instrument_url).await?);
        }
        let refs: Vec<&str> = symbols.iter().map(String::as_str).collect();
        self.get_quotes(&refs).await
    }

    /// The list of available markets.
    pub async fn get_markets(&self) -> Result<Vec<Market>> {
        self.get_paginated(&markets_url(), &[]).await
    }

    /// Today's opening/closing hours for a market (by `mic`).
    pub async fn get_market_today_hours(&self, market: &str) -> Result<MarketHours> {
        let markets = self.get_markets().await?;
        let found = markets
            .into_iter()
            .find(|m| m.mic.as_deref() == Some(market))
            .ok_or_else(|| {
                Error::not_found("not a valid market mic; check get_markets() for valid values")
            })?;
        let url = found
            .todays_hours
            .ok_or_else(|| Error::not_found("market has no todays_hours url"))?;
        self.get_regular(&url, &[]).await
    }

    /// Hours for the next open trading day after today.
    pub async fn get_market_next_open_hours(&self, market: &str) -> Result<MarketHours> {
        let today = self.get_market_today_hours(market).await?;
        let url = today
            .next_open_hours
            .ok_or_else(|| Error::not_found("no next_open_hours for market"))?;
        self.get_regular(&url, &[]).await
    }

    /// Hours for the next open trading day after a specific date (`YYYY-MM-DD`).
    pub async fn get_market_next_open_hours_after_date(
        &self,
        market: &str,
        date: &str,
    ) -> Result<MarketHours> {
        let hours = self.get_market_hours(market, date).await?;
        let url = hours
            .next_open_hours
            .ok_or_else(|| Error::not_found("no next_open_hours for market/date"))?;
        self.get_regular(&url, &[]).await
    }

    /// Opening/closing hours for a market on a specific date (`YYYY-MM-DD`).
    pub async fn get_market_hours(&self, market: &str, date: &str) -> Result<MarketHours> {
        self.get_regular(&market_hours_url(market, date), &[]).await
    }

    /// All tradeable currency pairs.
    pub async fn get_currency_pairs(&self) -> Result<Vec<CurrencyPair>> {
        self.get_results(&currency_url(), &[]).await
    }

    /// Whether a market (by `mic`) is open right now during regular hours.
    pub async fn is_market_open_now(&self, market: &str) -> Result<bool> {
        Ok(self.get_market_today_hours(market).await?.is_open_now())
    }

    /// Whether a stock's trading is currently halted (from its quote).
    pub async fn is_trading_halted(&self, symbol: &str) -> Result<bool> {
        let quotes = self.get_quotes(&[symbol]).await?;
        Ok(quotes
            .into_iter()
            .next()
            .and_then(|q| q.trading_halted)
            .unwrap_or(false))
    }
}
