//! Typed responses for the `options` endpoints.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// An option instrument (`get_option_instrument_data*`, `find_tradable_options`).
///
/// When returned by the `find_options_by_*` helpers it is merged with the
/// corresponding [`OptionMarketData`] fields (captured in [`extra`](OptionInstrument::extra)).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionInstrument {
    pub id: String,
    pub url: Option<String>,
    pub chain_id: Option<String>,
    pub chain_symbol: Option<String>,
    pub expiration_date: Option<String>,
    pub strike_price: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub state: Option<String>,
    pub tradability: Option<String>,
    pub rhs_tradability: Option<String>,
    pub issue_date: Option<String>,
    pub min_ticks: Option<Value>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Greeks + pricing for an option (`get_option_market_data*`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionMarketData {
    pub adjusted_mark_price: Option<String>,
    pub ask_price: Option<String>,
    pub ask_size: Option<i64>,
    pub bid_price: Option<String>,
    pub bid_size: Option<i64>,
    pub break_even_price: Option<String>,
    pub chance_of_profit_long: Option<String>,
    pub chance_of_profit_short: Option<String>,
    pub delta: Option<String>,
    pub gamma: Option<String>,
    pub theta: Option<String>,
    pub vega: Option<String>,
    pub rho: Option<String>,
    pub high_price: Option<String>,
    pub low_price: Option<String>,
    pub implied_volatility: Option<String>,
    pub instrument: Option<String>,
    pub instrument_id: Option<String>,
    pub last_trade_price: Option<String>,
    pub last_trade_size: Option<i64>,
    pub mark_price: Option<String>,
    pub open_interest: Option<i64>,
    pub previous_close_date: Option<String>,
    pub previous_close_price: Option<String>,
    pub volume: Option<i64>,
    pub symbol: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An options chain (`get_chains`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionChain {
    pub id: Option<String>,
    pub symbol: Option<String>,
    pub can_open_position: Option<bool>,
    pub cash_component: Option<Value>,
    pub expiration_dates: Vec<String>,
    pub trade_value_multiplier: Option<String>,
    pub underlying_instruments: Vec<UnderlyingInstrument>,
    pub min_ticks: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An underlying instrument inside an [`OptionChain`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UnderlyingInstrument {
    pub id: Option<String>,
    pub instrument: Option<String>,
    pub quantity: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An aggregated or single option position (`get_aggregate_positions`, `get_*_option_positions`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionPosition {
    pub id: Option<String>,
    pub account: Option<String>,
    pub chain_id: Option<String>,
    pub symbol: Option<String>,
    pub strategy: Option<String>,
    pub average_open_price: Option<String>,
    pub direction: Option<String>,
    pub intraday_average_open_price: Option<String>,
    pub intraday_direction: Option<String>,
    pub intraday_quantity: Option<String>,
    pub quantity: Option<String>,
    pub legs: Vec<Value>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
