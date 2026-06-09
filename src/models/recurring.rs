//! Typed responses for the `recurring_investments` endpoints (v2).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A recurring investment schedule (`get_recurring_investments`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecurringInvestment {
    pub id: Option<String>,
    pub account_number: Option<String>,
    pub amount: Option<Value>,
    pub frequency: Option<String>,
    pub state: Option<String>,
    pub investment_asset: Option<Value>,
    pub source_of_funds: Option<String>,
    pub start_date: Option<String>,
    pub next_investment_date: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The next scheduled investment date (`get_next_investment_date`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NextInvestmentDate {
    pub next_investment_date: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
