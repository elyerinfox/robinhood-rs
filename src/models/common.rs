//! Small shared value objects used across several response types.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A Robinhood money object, e.g. `{"amount": "1.23", "currency_code": "USD"}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MoneyAmount {
    pub amount: Option<String>,
    pub currency_code: Option<String>,
    pub currency_id: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A currency description embedded in crypto currency pairs / positions.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CurrencyInfo {
    pub code: Option<String>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub increment: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub brand_color: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
