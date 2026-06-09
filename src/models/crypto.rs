//! Typed responses for the `crypto` endpoints.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::common::CurrencyInfo;

/// The crypto sub-account (`load_crypto_profile`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CryptoAccount {
    pub apex_account_number: Option<String>,
    pub created_at: Option<String>,
    pub id: Option<String>,
    pub rhs_account_number: Option<String>,
    pub status: Option<String>,
    pub status_reason_code: Option<String>,
    pub updated_at: Option<String>,
    pub user_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A held crypto position (`get_crypto_positions`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CryptoPosition {
    pub account_id: Option<String>,
    pub cost_basis: Option<String>,
    pub created_at: Option<String>,
    pub currency: Option<CurrencyInfo>,
    pub id: Option<String>,
    pub quantity: Option<String>,
    pub quantity_available: Option<String>,
    pub quantity_held_for_buy: Option<String>,
    pub quantity_held_for_sell: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A crypto quote (`get_crypto_quote`, `get_crypto_quote_from_id`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CryptoQuote {
    pub ask_price: Option<String>,
    pub bid_price: Option<String>,
    pub high_price: Option<String>,
    pub id: Option<String>,
    pub low_price: Option<String>,
    pub mark_price: Option<String>,
    pub open_price: Option<String>,
    pub symbol: Option<String>,
    pub volume: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
