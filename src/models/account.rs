//! Typed responses for the `account` endpoints.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Unified account snapshot (`load_phoenix_account`). Money fields are returned
/// as nested `{amount, currency_code}` objects and kept as raw [`Value`]s.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PhoenixAccount {
    pub account_buying_power: Option<Value>,
    pub cash_available_from_instant_deposits: Option<Value>,
    pub cash_held_for_currency_orders: Option<Value>,
    pub cash_held_for_dividends: Option<Value>,
    pub cash_held_for_equity_orders: Option<Value>,
    pub cash_held_for_options_collateral: Option<Value>,
    pub cash_held_for_orders: Option<Value>,
    pub crypto: Option<Value>,
    pub crypto_buying_power: Option<Value>,
    pub equities: Option<Value>,
    pub extended_hours_portfolio_equity: Option<Value>,
    pub instant_allocated: Option<Value>,
    pub levered_amount: Option<Value>,
    pub near_margin_call: Option<bool>,
    pub options_buying_power: Option<Value>,
    pub portfolio_equity: Option<Value>,
    pub portfolio_previous_close: Option<Value>,
    pub previous_close: Option<Value>,
    pub regular_hours_portfolio_equity: Option<Value>,
    pub total_equity: Option<Value>,
    pub total_extended_hours_equity: Option<Value>,
    pub total_extended_hours_market_value: Option<Value>,
    pub total_market_value: Option<Value>,
    pub total_regular_hours_equity: Option<Value>,
    pub total_regular_hours_market_value: Option<Value>,
    pub uninvested_cash: Option<Value>,
    pub withdrawable_cash: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Portfolio equity over time (`get_historical_portfolio`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PortfolioHistoricals {
    pub adjusted_open_equity: Option<String>,
    pub adjusted_previous_close_equity: Option<String>,
    pub open_equity: Option<String>,
    pub open_time: Option<String>,
    pub interval: Option<String>,
    pub span: Option<String>,
    pub bounds: Option<String>,
    pub total_return: Option<String>,
    pub equity_historicals: Vec<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Timestamp of the latest viewed notification (`get_latest_notification`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LatestNotification {
    pub last_viewed_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A held (or historically held) stock position (`get_all_positions`, ...).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Position {
    pub url: Option<String>,
    pub instrument: Option<String>,
    pub instrument_id: Option<String>,
    pub account: Option<String>,
    pub account_number: Option<String>,
    pub average_buy_price: Option<String>,
    pub pending_average_buy_price: Option<String>,
    pub quantity: Option<String>,
    pub intraday_average_buy_price: Option<String>,
    pub intraday_quantity: Option<String>,
    pub shares_held_for_buys: Option<String>,
    pub shares_held_for_sells: Option<String>,
    pub shares_held_for_stock_grants: Option<String>,
    pub shares_held_for_options_collateral: Option<String>,
    pub shares_held_for_options_events: Option<String>,
    pub shares_pending_from_options_events: Option<String>,
    pub updated_at: Option<String>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An open tax lot for a position (`get_tax_lots`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TaxLot {
    pub account_number: Option<String>,
    pub instrument_id: Option<String>,
    pub open_lot_id: Option<String>,
    pub open_tran_type: Option<String>,
    pub order_id: Option<String>,
    pub quantity: Option<String>,
    pub quantity_available: Option<String>,
    pub book_cost_basis: Option<Value>,
    pub tax_cost_basis: Option<Value>,
    pub book_proceeds: Option<Value>,
    pub open_date: Option<String>,
    pub term: Option<String>,
    pub is_selectable: Option<bool>,
    pub cost_per_share: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A tax lot selected for a sell-by-lot order (`get_selected_tax_lots`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SelectedTaxLot {
    pub id: Option<String>,
    pub original_quantity: Option<String>,
    pub active_quantity: Option<String>,
    pub account_number: Option<String>,
    pub instrument_id: Option<String>,
    pub order_id: Option<String>,
    pub open_lot_id: Option<String>,
    pub tax_cost_basis_per_share: Option<Value>,
    pub term: Option<String>,
    pub tax_lot_open_date: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A closed/settled tax lot for a sell order (`get_closed_tax_lots`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ClosedTaxLot {
    pub id: Option<String>,
    pub account_number: Option<String>,
    pub instrument_id: Option<String>,
    pub order_id: Option<String>,
    pub open_lot_id: Option<String>,
    pub quantity: Option<String>,
    pub term: Option<String>,
    pub realized_cost_basis: Option<Value>,
    pub proceeds: Option<Value>,
    pub close_date: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A dividend transaction (`get_dividends`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dividend {
    pub id: Option<String>,
    pub url: Option<String>,
    pub account: Option<String>,
    pub instrument: Option<String>,
    pub amount: Option<String>,
    pub rate: Option<String>,
    pub position: Option<String>,
    pub withholding: Option<String>,
    pub record_date: Option<String>,
    pub payable_date: Option<String>,
    pub paid_at: Option<String>,
    pub state: Option<String>,
    pub nra_withholding: Option<String>,
    pub drip_enabled: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Aggregated dividend figures for one instrument (`get_dividends_by_instrument`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DividendSummary {
    pub dividend_rate: String,
    pub total_dividend: String,
    pub amount_paid_to_date: String,
}

/// A generic, lightly-typed account record (transfers, notifications, fees, ...).
///
/// These endpoints have many undocumented fields; the common ones are surfaced
/// and everything else is preserved in [`extra`](GenericRecord::extra).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GenericRecord {
    pub id: Option<String>,
    pub url: Option<String>,
    pub state: Option<String>,
    pub amount: Option<Value>,
    pub direction: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A linked bank account (`get_linked_bank_accounts`, `get_bank_account_info`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BankAccount {
    pub id: Option<String>,
    pub url: Option<String>,
    pub bank_account_holder_name: Option<String>,
    pub bank_account_nickname: Option<String>,
    pub bank_account_number: Option<String>,
    pub bank_account_type: Option<String>,
    pub bank_routing_number: Option<String>,
    pub verified: Option<bool>,
    pub verification_method: Option<String>,
    pub state: Option<String>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A document released by Robinhood (`get_documents`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub id: Option<String>,
    pub url: Option<String>,
    pub download_url: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub date: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub insert_1_url: Option<String>,
    pub account: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A watchlist (`get_all_watchlists` results).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Watchlist {
    pub id: Option<String>,
    pub url: Option<String>,
    pub user: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One stock's computed holding entry (`build_holdings`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Holding {
    pub price: String,
    pub quantity: String,
    pub average_buy_price: String,
    pub equity: String,
    pub percent_change: String,
    pub intraday_percent_change: String,
    pub equity_change: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub id: String,
    pub pe_ratio: String,
    pub percentage: String,
    /// Present only when `with_dividends` was requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dividend_rate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_dividend: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_paid_to_date: Option<String>,
}

/// Map of ticker → [`Holding`] returned by `build_holdings`.
pub type Holdings = HashMap<String, Holding>;

/// Summary figures for the account (`build_user_profile`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAccountSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_hours_equity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash: Option<String>,
    pub dividend_total: f64,
}
