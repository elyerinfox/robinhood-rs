//! Pure-logic and (de)serialization tests — no network.

use robinhood_rs::models::{AccountProfile, Quote};
use robinhood_rs::{inputs_to_set, round_price};

#[test]
fn round_price_uses_robinhood_precision() {
    // > 1.0 -> 2 dp
    assert_eq!(round_price(123.456789), 123.46);
    // < 1.0 -> 4 dp
    assert_eq!(round_price(0.123456), 0.1235);
    // <= 0.01 -> 6 dp
    assert_eq!(round_price(0.00123456), 0.001235);
}

#[test]
fn inputs_to_set_normalizes_and_dedupes_preserving_order() {
    let out = inputs_to_set(&[" aapl ", "MSFT", "aapl", "tsla"]);
    assert_eq!(out, vec!["AAPL", "MSFT", "TSLA"]);
}

#[test]
fn account_profile_deserializes_live_response() {
    // A representative subset of a real `GET /accounts/` result. The key
    // regression: `rhs_account_number` is an INTEGER, not a string.
    let json = r#"{
        "url": "https://api.robinhood.com/accounts/5UE15141/",
        "portfolio_cash": "0.3800",
        "account_number": "5UE15141",
        "type": "margin",
        "brokerage_account_type": "individual",
        "buying_power": "0.3800",
        "cash": "0.3800",
        "cash_balances": null,
        "margin_balances": { "sma": "0", "leverage_enabled": false },
        "instant_eligibility": { "state": "ok" },
        "option_level": "option_level_2",
        "is_pinnacle_account": true,
        "rhs_account_number": 144151412,
        "is_default": true,
        "group_id": null,
        "a_brand_new_field_robinhood_just_added": "surprise"
    }"#;

    let account: AccountProfile = serde_json::from_str(json).expect("should deserialize");
    assert_eq!(account.account_number.as_deref(), Some("5UE15141"));
    assert_eq!(account.kind.as_deref(), Some("margin"));
    assert_eq!(account.rhs_account_number, Some(144_151_412));
    assert_eq!(account.is_default, Some(true));
    // A JSON `null` deserializes to `None` for an `Option<Value>` field.
    assert!(account.cash_balances.is_none());
    // Unknown fields are preserved rather than dropped or erroring.
    assert!(
        account
            .extra
            .contains_key("a_brand_new_field_robinhood_just_added")
    );
}

#[test]
fn quote_keeps_string_prices_and_captures_extras() {
    let json = r#"{
        "ask_price": "150.0000",
        "ask_size": 100,
        "bid_price": "149.5000",
        "symbol": "AAPL",
        "trading_halted": false,
        "future_field": 42
    }"#;

    let quote: Quote = serde_json::from_str(json).expect("should deserialize");
    assert_eq!(quote.ask_price.as_deref(), Some("150.0000"));
    assert_eq!(quote.ask_size, Some(100));
    assert_eq!(quote.trading_halted, Some(false));
    assert_eq!(quote.extra.get("future_field").and_then(|v| v.as_i64()), Some(42));
}

#[test]
fn totp_matches_rfc6238_vectors() {
    // RFC 6238 Appendix B, SHA-1, secret = ASCII "12345678901234567890".
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    assert_eq!(robinhood_rs::totp::generate_totp_at(secret, 59).unwrap(), "287082");
    assert_eq!(
        robinhood_rs::totp::generate_totp_at(secret, 1_111_111_109).unwrap(),
        "081804"
    );
    // Whitespace and case in the secret are tolerated.
    let messy = "gezd gnbv gy3t qojq gezd gnbv gy3t qojq";
    assert_eq!(robinhood_rs::totp::generate_totp_at(messy, 59).unwrap(), "287082");
}

#[test]
fn require_login_macro_names_the_calling_method() {
    // A login-required method on a fresh client must error, and the
    // auto-derived name in the error must be the bare method name.
    let rh = robinhood_rs::blocking::Client::new().expect("runtime");
    let err = rh.get_dividends().expect_err("should require login");
    let msg = err.to_string();
    assert!(msg.contains("get_dividends"), "error was: {msg}");
    assert!(!msg.contains("::"), "name should be bare, was: {msg}");
}

#[test]
fn missing_fields_default_rather_than_error() {
    // An almost-empty object must still deserialize (everything optional).
    let quote: Quote = serde_json::from_str("{}").expect("empty object should deserialize");
    assert!(quote.symbol.is_none());
    assert!(quote.extra.is_empty());
}
