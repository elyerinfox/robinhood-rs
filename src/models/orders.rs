//! Typed responses for the `orders` endpoints (stock / option / crypto).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A lot to close in an `order_sell_tax_lot` request.
#[derive(Debug, Clone)]
pub struct TaxLotSpec {
    /// The open lot id (from `get_tax_lots`).
    pub open_lot_id: String,
    /// The quantity to sell from this lot.
    pub quantity: String,
}

/// One leg of an option spread order (input to `order_option_spread`).
#[derive(Debug, Clone)]
pub struct SpreadLeg {
    /// Expiration date in `YYYY-MM-DD`.
    pub expiration_date: String,
    /// Strike price.
    pub strike: String,
    /// `"call"` or `"put"`.
    pub option_type: String,
    /// `"open"` or `"close"`.
    pub effect: String,
    /// `"buy"` or `"sell"`.
    pub action: String,
    /// Leg ratio quantity.
    pub ratio_quantity: u32,
}

/// A single execution (fill) inside an order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Execution {
    pub price: Option<String>,
    pub quantity: Option<String>,
    pub settlement_date: Option<String>,
    pub timestamp: Option<String>,
    pub id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A stock order (`get_*_stock_orders`, returned when placing equity orders).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StockOrder {
    pub id: Option<String>,
    pub ref_id: Option<String>,
    pub url: Option<String>,
    pub account: Option<String>,
    pub instrument: Option<String>,
    pub instrument_id: Option<String>,
    pub symbol: Option<String>,
    pub cumulative_quantity: Option<String>,
    pub quantity: Option<String>,
    pub price: Option<String>,
    pub average_price: Option<String>,
    pub stop_price: Option<String>,
    pub fees: Option<String>,
    pub state: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub side: Option<String>,
    pub time_in_force: Option<String>,
    pub trigger: Option<String>,
    pub cancel: Option<String>,
    pub executions: Vec<Execution>,
    pub extended_hours: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub last_transaction_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One leg of an option order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionLeg {
    pub id: Option<String>,
    pub option: Option<String>,
    pub position_effect: Option<String>,
    pub ratio_quantity: Option<String>,
    pub side: Option<String>,
    pub expiration_date: Option<String>,
    pub strike_price: Option<String>,
    pub option_type: Option<String>,
    pub executions: Vec<Execution>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An option order (`get_*_option_orders`, returned when placing option orders).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionOrder {
    pub id: Option<String>,
    pub ref_id: Option<String>,
    pub account: Option<String>,
    pub chain_id: Option<String>,
    pub chain_symbol: Option<String>,
    pub direction: Option<String>,
    pub legs: Vec<OptionLeg>,
    pub price: Option<String>,
    pub stop_price: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub quantity: Option<String>,
    pub processed_quantity: Option<String>,
    pub pending_quantity: Option<String>,
    pub state: Option<String>,
    pub time_in_force: Option<String>,
    pub trigger: Option<String>,
    pub opening_strategy: Option<String>,
    pub closing_strategy: Option<String>,
    pub premium: Option<String>,
    pub processed_premium: Option<String>,
    pub cancel_url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A crypto order (`get_*_crypto_orders`, returned when placing crypto orders).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CryptoOrder {
    pub id: Option<String>,
    pub ref_id: Option<String>,
    pub account_id: Option<String>,
    pub currency_pair_id: Option<String>,
    pub price: Option<String>,
    pub quantity: Option<String>,
    pub average_price: Option<String>,
    pub cumulative_quantity: Option<String>,
    /// Crypto orders return `fees` as a list of fee objects (often empty).
    pub fees: Option<Value>,
    pub state: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub side: Option<String>,
    pub time_in_force: Option<String>,
    pub cancel_url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub last_transaction_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
