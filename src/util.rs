//! Pure helper functions ported from `robin_stocks/robinhood/helper.py`.

use std::collections::HashSet;

/// Rounds a price to the decimal precision Robinhood accepts.
///
/// * `<= 0.01` → 6 dp
/// * `< 1.0` → 4 dp
/// * otherwise → 2 dp
pub fn round_price(price: f64) -> f64 {
    let decimals: i32 = if price <= 1e-2 {
        6
    } else if price < 1.0 {
        4
    } else {
        2
    };
    let factor = 10f64.powi(decimals);
    (price * factor).round() / factor
}

/// De-duplicates and normalizes ticker symbols, preserving input order.
///
/// Each symbol is trimmed and upper-cased; duplicates are removed. Mirrors
/// `inputs_to_set`.
pub fn inputs_to_set<S: AsRef<str>>(symbols: &[S]) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for symbol in symbols {
        let normalized = symbol.as_ref().trim().to_uppercase();
        if !normalized.is_empty() && seen.insert(normalized.clone()) {
            out.push(normalized);
        }
    }
    out
}

/// Normalizes a single ticker symbol (trim + upper-case).
pub(crate) fn normalize_symbol(symbol: &str) -> String {
    symbol.trim().to_uppercase()
}

pub(crate) fn error_ticker_does_not_exist(ticker: &str) -> String {
    format!("Warning: \"{ticker}\" is not a valid stock ticker. It is being ignored")
}
