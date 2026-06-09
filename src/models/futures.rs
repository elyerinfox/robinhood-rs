//! Typed responses for the `futures` endpoints (v2).
//!
//! The futures API is newer/less documented and uses camelCase keys with nested
//! `{amount, currency_code}` money objects, so the numeric fields are kept as
//! raw [`Value`]s and each struct carries an `extra` catch-all.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A futures contract (`get_futures_contract`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FuturesContract {
    pub id: Option<String>,
    pub symbol: Option<String>,
    #[serde(rename = "displaySymbol")]
    pub display_symbol: Option<String>,
    pub description: Option<String>,
    pub multiplier: Option<Value>,
    pub expiration: Option<String>,
    pub tradability: Option<String>,
    pub state: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A real-time futures quote (`get_futures_quote`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FuturesQuote {
    pub bid_price: Option<Value>,
    pub bid_size: Option<Value>,
    pub ask_price: Option<Value>,
    pub ask_size: Option<Value>,
    pub last_trade_price: Option<Value>,
    pub last_trade_size: Option<Value>,
    pub state: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A futures order (`get_all_futures_orders`, `get_filled_futures_orders`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FuturesOrder {
    pub order_id: Option<String>,
    pub order_state: Option<String>,
    pub order_legs: Vec<Value>,
    pub quantity: Option<Value>,
    pub filled_quantity: Option<Value>,
    pub average_price: Option<Value>,
    pub realized_pnl: Option<Value>,
    pub total_fee: Option<Value>,
    pub total_commission: Option<Value>,
    pub total_gold_savings: Option<Value>,
    pub order_executions: Vec<Value>,
    pub position_effect_at_placement_time: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Extracted P&L for a single futures order (`extract_futures_pnl`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FuturesPnl {
    pub realized_pnl: f64,
    pub realized_pnl_without_fees: f64,
    pub total_fee: f64,
    pub total_commission: f64,
    pub total_gold_savings: f64,
}

/// Aggregate P&L across futures orders (`calculate_total_futures_pnl`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FuturesPnlTotals {
    pub total_pnl: f64,
    pub total_pnl_without_fees: f64,
    pub total_fees: f64,
    pub total_commissions: f64,
    pub total_gold_savings: f64,
    pub num_orders: u64,
}
