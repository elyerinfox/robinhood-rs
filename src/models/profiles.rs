//! Typed responses for the `profiles` endpoints.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Account profile (`load_account_profile`) — day-trading info, cash, buying power.
///
/// Field names/types are kept in sync with a live
/// `GET /accounts/?default_to_all_accounts=true` response. Note that
/// `rhs_account_number` is returned as an **integer**, not a string.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountProfile {
    pub url: Option<String>,
    pub portfolio_cash: Option<String>,
    pub can_downgrade_to_cash: Option<String>,
    pub user: Option<String>,
    pub account_number: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub brokerage_account_type: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub deactivated: Option<bool>,
    pub deposit_halted: Option<bool>,
    pub withdrawal_halted: Option<bool>,
    pub only_position_closing_trades: Option<bool>,
    pub buying_power: Option<String>,
    pub onbp: Option<String>,
    pub cash_available_for_withdrawal: Option<String>,
    pub cash_available_for_withdrawal_without_margin: Option<String>,
    pub cash: Option<String>,
    pub amount_eligible_for_deposit_cancellation: Option<String>,
    pub cash_held_for_orders: Option<String>,
    pub uncleared_deposits: Option<String>,
    pub sma: Option<String>,
    pub sma_held_for_orders: Option<String>,
    pub unsettled_funds: Option<String>,
    pub unsettled_debit: Option<String>,
    pub crypto_buying_power: Option<String>,
    pub max_ach_early_access_amount: Option<String>,
    pub cash_balances: Option<Value>,
    pub margin_balances: Option<Value>,
    pub sweep_enabled: Option<bool>,
    pub sweep_enrolled: Option<bool>,
    pub instant_eligibility: Option<Value>,
    pub option_level: Option<String>,
    pub is_pinnacle_account: Option<bool>,
    /// Robinhood returns this as an integer.
    pub rhs_account_number: Option<i64>,
    pub state: Option<String>,
    pub active_subscription_id: Option<String>,
    pub locked: Option<bool>,
    pub permanently_deactivated: Option<bool>,
    pub ipo_access_restricted: Option<bool>,
    pub ipo_access_restricted_reason: Option<Value>,
    pub received_ach_debit_locked: Option<bool>,
    pub drip_enabled: Option<bool>,
    pub eligible_for_fractionals: Option<bool>,
    pub eligible_for_drip: Option<bool>,
    pub eligible_for_cash_management: Option<bool>,
    pub cash_management_enabled: Option<bool>,
    pub option_trading_on_expiration_enabled: Option<bool>,
    pub cash_held_for_options_collateral: Option<String>,
    pub fractional_position_closing_only: Option<bool>,
    pub user_id: Option<String>,
    pub rhs_stock_loan_consent_status: Option<String>,
    pub equity_trading_lock: Option<String>,
    pub option_trading_lock: Option<String>,
    pub disable_adt: Option<bool>,
    pub management_type: Option<String>,
    pub dynamic_instant_limit: Option<String>,
    pub affiliate: Option<String>,
    pub second_trade_suitability_completed: Option<bool>,
    pub has_futures_account: Option<bool>,
    pub is_default: Option<bool>,
    pub car_valid_until: Option<String>,
    pub nickname: Option<String>,
    pub ref_id: Option<String>,
    pub is_original: Option<bool>,
    pub user_real_instant_limit: Option<String>,
    pub user_dynamic_instant_limit: Option<String>,
    pub cash_available_trading_only: Option<bool>,
    pub cash_available_trading_only_expiry_date: Option<Value>,
    pub agentic_allowed: Option<bool>,
    pub group_id: Option<Value>,
    pub group_type: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Basic personal profile (`load_basic_profile`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BasicProfile {
    pub user: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zipcode: Option<String>,
    pub phone_number: Option<String>,
    pub marital_status: Option<String>,
    pub date_of_birth: Option<String>,
    pub citizenship: Option<String>,
    pub country_of_residence: Option<String>,
    pub number_dependents: Option<i64>,
    pub signup_as_rhs: Option<bool>,
    pub tax_id_ssn: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Investment questionnaire answers (`load_investment_profile`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InvestmentProfile {
    pub user: Option<String>,
    pub total_net_worth: Option<String>,
    pub annual_income: Option<String>,
    pub source_of_funds: Option<String>,
    pub investment_objective: Option<String>,
    pub investment_experience: Option<String>,
    pub liquid_net_worth: Option<String>,
    pub risk_tolerance: Option<String>,
    pub tax_bracket: Option<String>,
    pub time_horizon: Option<String>,
    pub liquidity_needs: Option<String>,
    pub investment_experience_collected: Option<bool>,
    pub suitability_verified: Option<bool>,
    pub option_trading_experience: Option<String>,
    pub professional_trader: Option<bool>,
    pub understand_option_spreads: Option<bool>,
    pub interested_in_options: Option<bool>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Portfolio profile (`load_portfolio_profile`) — equity, market value, margin.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PortfolioProfile {
    pub url: Option<String>,
    pub account: Option<String>,
    pub start_date: Option<String>,
    pub market_value: Option<String>,
    pub equity: Option<String>,
    pub extended_hours_market_value: Option<String>,
    pub extended_hours_equity: Option<String>,
    pub extended_hours_portfolio_equity: Option<String>,
    pub last_core_market_value: Option<String>,
    pub last_core_equity: Option<String>,
    pub last_core_portfolio_equity: Option<String>,
    pub excess_margin: Option<String>,
    pub excess_maintenance: Option<String>,
    pub excess_margin_with_uncleared_deposits: Option<String>,
    pub excess_maintenance_with_uncleared_deposits: Option<String>,
    pub equity_previous_close: Option<String>,
    pub portfolio_equity_previous_close: Option<String>,
    pub adjusted_equity_previous_close: Option<String>,
    pub adjusted_portfolio_equity_previous_close: Option<String>,
    pub withdrawable_amount: Option<String>,
    pub unwithdrawable_deposits: Option<String>,
    pub unwithdrawable_grants: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Security profile (`load_security_profile`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityProfile {
    pub user: Option<String>,
    pub object_to_disclosure: Option<bool>,
    pub sweep_consent: Option<bool>,
    pub control_person: Option<bool>,
    pub control_person_security_symbol: Option<String>,
    pub security_affiliated_employee: Option<bool>,
    pub security_affiliated_firm_relationship: Option<String>,
    pub security_affiliated_firm_name: Option<String>,
    pub security_affiliated_person_name: Option<String>,
    pub security_affiliated_address: Option<String>,
    pub stock_loan_consent_status: Option<String>,
    pub agreed_to_rhs: Option<bool>,
    pub agreed_to_rhs_margin: Option<bool>,
    pub rhs_stock_loan_consent_status: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// User profile (`load_user_profile`) — username, email, profile links.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub url: Option<String>,
    pub id: Option<String>,
    pub id_info: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub email_verified: Option<bool>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub origin: Option<Value>,
    pub profile_name: Option<String>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
