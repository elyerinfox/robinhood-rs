//! Typed responses for the `markets` endpoints.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::common::CurrencyInfo;

/// A tradeable market/exchange (`get_markets`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Market {
    pub url: Option<String>,
    pub todays_hours: Option<String>,
    pub mic: Option<String>,
    pub operating_mic: Option<String>,
    pub acronym: Option<String>,
    pub name: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub website: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Opening/closing hours for a market on a date (`get_market_hours`, ...).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MarketHours {
    pub date: Option<String>,
    pub is_open: Option<bool>,
    pub opens_at: Option<String>,
    pub closes_at: Option<String>,
    pub extended_opens_at: Option<String>,
    pub extended_closes_at: Option<String>,
    pub previous_open_hours: Option<String>,
    pub next_open_hours: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A top S&P 500 mover (`get_top_movers_sp500`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sp500Mover {
    pub instrument_url: Option<String>,
    pub symbol: Option<String>,
    pub updated_at: Option<String>,
    pub price_movement: Option<Value>,
    pub description: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl MarketHours {
    /// Whether the market is open *right now* during regular hours.
    ///
    /// Returns `false` if it isn't a trading day (`is_open != Some(true)`), if
    /// the session timestamps are missing, or if the current time is outside
    /// `[opens_at, closes_at)`.
    pub fn is_open_now(&self) -> bool {
        self.session_contains_now(self.opens_at.as_deref(), self.closes_at.as_deref())
    }

    /// Whether the market is open *right now* including extended hours.
    pub fn is_extended_open_now(&self) -> bool {
        self.session_contains_now(
            self.extended_opens_at.as_deref(),
            self.extended_closes_at.as_deref(),
        )
    }

    fn session_contains_now(&self, open: Option<&str>, close: Option<&str>) -> bool {
        if self.is_open != Some(true) {
            return false;
        }
        let (Some(open), Some(close)) = (open, close) else {
            return false;
        };
        let parse = |s: &str| {
            chrono::DateTime::parse_from_rfc3339(s)
                .ok()
                .map(|d| d.with_timezone(&chrono::Utc))
        };
        match (parse(open), parse(close)) {
            (Some(opens), Some(closes)) => {
                let now = chrono::Utc::now();
                now >= opens && now < closes
            }
            _ => false,
        }
    }
}

/// A tradeable currency pair (`get_currency_pairs`, `get_crypto_currency_pairs`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CurrencyPair {
    pub asset_currency: Option<CurrencyInfo>,
    pub display_only: Option<bool>,
    pub id: Option<String>,
    pub max_order_size: Option<String>,
    pub min_order_size: Option<String>,
    pub min_order_price_increment: Option<String>,
    pub min_order_quantity_increment: Option<String>,
    pub name: Option<String>,
    pub quote_currency: Option<CurrencyInfo>,
    pub symbol: Option<String>,
    pub tradability: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
