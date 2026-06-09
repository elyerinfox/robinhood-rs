//! Typed responses for the `stocks` endpoints.
//!
//! Robinhood returns most numeric values (prices, ratios, quantities) as
//! *strings*; those fields are kept as `String` here to round-trip faithfully.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A price quote (`get_quotes`, `get_stock_quote_by_*`, movers, market tags).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Quote {
    pub ask_price: Option<String>,
    pub ask_size: Option<i64>,
    pub bid_price: Option<String>,
    pub bid_size: Option<i64>,
    pub last_trade_price: Option<String>,
    pub last_extended_hours_trade_price: Option<String>,
    pub previous_close: Option<String>,
    pub adjusted_previous_close: Option<String>,
    pub previous_close_date: Option<String>,
    pub symbol: Option<String>,
    pub trading_halted: Option<bool>,
    pub has_traded: Option<bool>,
    pub last_trade_price_source: Option<String>,
    pub updated_at: Option<String>,
    pub instrument: Option<String>,
    pub instrument_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Fundamental data for a stock (`get_fundamentals`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fundamentals {
    pub open: Option<String>,
    pub high: Option<String>,
    pub low: Option<String>,
    pub volume: Option<String>,
    pub average_volume_2_weeks: Option<String>,
    pub average_volume: Option<String>,
    pub high_52_weeks: Option<String>,
    pub dividend_yield: Option<String>,
    #[serde(rename = "float")]
    pub float_shares: Option<String>,
    pub low_52_weeks: Option<String>,
    pub market_cap: Option<String>,
    pub pb_ratio: Option<String>,
    pub pe_ratio: Option<String>,
    pub shares_outstanding: Option<String>,
    pub description: Option<String>,
    pub instrument: Option<String>,
    pub ceo: Option<String>,
    pub headquarters_city: Option<String>,
    pub headquarters_state: Option<String>,
    pub sector: Option<String>,
    pub industry: Option<String>,
    pub num_employees: Option<i64>,
    pub year_founded: Option<i64>,
    pub symbol: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Market-held instrument data (`get_instruments_by_symbols`, `find_instrument_data`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Instrument {
    pub id: String,
    pub url: Option<String>,
    pub quote: Option<String>,
    pub fundamentals: Option<String>,
    pub splits: Option<String>,
    pub state: Option<String>,
    pub market: Option<String>,
    pub simple_name: Option<String>,
    pub name: Option<String>,
    pub tradeable: Option<bool>,
    pub tradability: Option<String>,
    pub symbol: Option<String>,
    pub bloomberg_unique: Option<String>,
    pub margin_initial_ratio: Option<String>,
    pub maintenance_ratio: Option<String>,
    pub country: Option<String>,
    pub day_trade_ratio: Option<String>,
    pub list_date: Option<String>,
    pub min_tick_size: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub tradable_chain_id: Option<String>,
    /// Index underlyings (SPX/NDX/...) return multiple chain ids here.
    pub tradable_chain_ids: Vec<String>,
    pub rhs_tradability: Option<String>,
    pub fractional_tradability: Option<String>,
    pub default_collar_fraction: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One time-bucket of historical price data (stocks, options, crypto share this shape).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Historical {
    pub begins_at: Option<String>,
    pub open_price: Option<String>,
    pub close_price: Option<String>,
    pub high_price: Option<String>,
    pub low_price: Option<String>,
    pub volume: Option<i64>,
    pub session: Option<String>,
    pub interpolated: Option<bool>,
    pub symbol: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A quarterly earnings entry (`get_earnings`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Earnings {
    pub symbol: Option<String>,
    pub instrument: Option<String>,
    pub year: Option<i64>,
    pub quarter: Option<i64>,
    pub eps: Option<Value>,
    pub report: Option<Value>,
    pub call: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A stock split record (`get_splits`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Split {
    pub url: Option<String>,
    pub instrument: Option<String>,
    pub execution_date: Option<String>,
    pub multiplier: Option<String>,
    pub divisor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A news story (`get_news`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct News {
    pub api_source: Option<String>,
    pub author: Option<String>,
    pub num_clicks: Option<i64>,
    pub preview_image_url: Option<String>,
    pub published_at: Option<String>,
    pub relay_url: Option<String>,
    pub source: Option<String>,
    pub summary: Option<String>,
    pub title: Option<String>,
    pub updated_at: Option<String>,
    pub url: Option<String>,
    pub uuid: Option<String>,
    pub related_instruments: Vec<String>,
    pub preview_text: Option<String>,
    pub currency_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Analyst ratings for a stock (`get_ratings`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ratings {
    pub summary: Option<Value>,
    pub ratings: Vec<Value>,
    pub instrument_id: Option<String>,
    pub ratings_published_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A corporate/position event tied to a stock (`get_events`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub account: Option<String>,
    pub cash_component: Option<Value>,
    pub chain_id: Option<String>,
    pub created_at: Option<String>,
    pub direction: Option<String>,
    pub equity_components: Option<Value>,
    pub event_date: Option<String>,
    pub id: Option<String>,
    pub option: Option<String>,
    pub position: Option<String>,
    pub quantity: Option<String>,
    pub state: Option<String>,
    pub total_cash_amount: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub underlying_price: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Level II market data (`get_pricebook_by_*`, Gold only).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pricebook {
    pub asks: Vec<Value>,
    pub bids: Vec<Value>,
    pub instrument_id: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
