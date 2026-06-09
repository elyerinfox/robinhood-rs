//! Endpoint URL builders, ported from `robin_stocks/robinhood/urls.py`.
//!
//! Upstream some builders (`chains_url`, `ratings_url`, ...) take a *symbol* and
//! resolve its instrument/chain id with a blocking network call. Here those
//! builders take the already-resolved id; the resolution happens in the API
//! layer so these stay pure.

const API: &str = "https://api.robinhood.com";
const NUMMUS: &str = "https://nummus.robinhood.com";

// --------------------------------- login ------------------------------------

pub(crate) fn login_url() -> String {
    format!("{API}/oauth2/token/")
}

pub(crate) fn challenge_url(challenge_id: &str) -> String {
    format!("{API}/challenge/{challenge_id}/respond/")
}

// -------------------------------- profiles ----------------------------------

pub(crate) fn account_profile_url(account_number: Option<&str>) -> String {
    match account_number {
        Some(n) => format!("{API}/accounts/{n}"),
        None => format!("{API}/accounts/?default_to_all_accounts=true"),
    }
}

pub(crate) fn basic_profile_url() -> String {
    format!("{API}/user/basic_info/")
}

pub(crate) fn investment_profile_url() -> String {
    format!("{API}/user/investment_profile/")
}

pub(crate) fn portfolio_profile_url(account_number: Option<&str>) -> String {
    match account_number {
        Some(n) => format!("{API}/portfolios/{n}"),
        None => format!("{API}/portfolios/"),
    }
}

pub(crate) fn security_profile_url() -> String {
    format!("{API}/user/additional_info/")
}

pub(crate) fn user_profile_url() -> String {
    format!("{API}/user/")
}

pub(crate) fn portfolios_historicals_url(account_number: &str) -> String {
    format!("{API}/portfolios/historicals/{account_number}/")
}

// --------------------------------- stocks -----------------------------------

pub(crate) fn earnings_url() -> String {
    format!("{API}/marketdata/earnings/")
}

pub(crate) fn events_url() -> String {
    format!("{API}/options/events/")
}

pub(crate) fn fundamentals_url() -> String {
    format!("{API}/fundamentals/")
}

pub(crate) fn historicals_url() -> String {
    format!("{API}/quotes/historicals/")
}

pub(crate) fn instruments_url() -> String {
    format!("{API}/instruments/")
}

pub(crate) fn news_url(symbol: &str) -> String {
    format!("{API}/midlands/news/{symbol}/?")
}

/// `popularity_url(instrument_id)` — upstream resolves the id from a symbol.
#[allow(dead_code)]
pub(crate) fn popularity_url(instrument_id: &str) -> String {
    format!("{API}/instruments/{instrument_id}/popularity/")
}

pub(crate) fn quotes_url() -> String {
    format!("{API}/quotes/")
}

/// `ratings_url(instrument_id)` — upstream resolves the id from a symbol.
pub(crate) fn ratings_url(instrument_id: &str) -> String {
    format!("{API}/midlands/ratings/{instrument_id}/")
}

/// `splits_url(instrument_id)` — upstream resolves the id from a symbol.
pub(crate) fn splits_url(instrument_id: &str) -> String {
    format!("{API}/instruments/{instrument_id}/splits/")
}

// --------------------------------- account ----------------------------------

pub(crate) fn phoenix_url() -> String {
    "https://phoenix.robinhood.com/accounts/unified".to_string()
}

pub(crate) fn positions_url(account_number: Option<&str>) -> String {
    match account_number {
        Some(n) => format!("{API}/positions/?account_number={n}"),
        None => format!("{API}/positions/"),
    }
}

pub(crate) fn banktransfers_url(direction: Option<&str>) -> String {
    if direction == Some("received") {
        format!("{API}/ach/received/transfers/")
    } else {
        format!("{API}/ach/transfers/")
    }
}

pub(crate) fn cardtransactions_url() -> String {
    "https://minerva.robinhood.com/history/transactions/".to_string()
}

pub(crate) fn unifiedtransfers_url() -> String {
    "https://bonfire.robinhood.com/paymenthub/unified_transfers/".to_string()
}

pub(crate) fn daytrades_url(account: &str) -> String {
    format!("{API}/accounts/{account}/recent_day_trades/")
}

pub(crate) fn dividends_url() -> String {
    format!("{API}/dividends/")
}

pub(crate) fn documents_url() -> String {
    format!("{API}/documents/")
}

#[allow(dead_code)]
pub(crate) fn withdrawl_url(bank_id: &str) -> String {
    format!("{API}/ach/relationships/{bank_id}/")
}

pub(crate) fn linked_url(id: Option<&str>, unlink: bool) -> String {
    match (id, unlink) {
        (Some(id), true) => format!("{API}/ach/relationships/{id}/unlink/"),
        (Some(id), false) => format!("{API}/ach/relationships/{id}/"),
        (None, _) => format!("{API}/ach/relationships/"),
    }
}

pub(crate) fn margin_url() -> String {
    format!("{API}/margin/calls/")
}

pub(crate) fn margininterest_url() -> String {
    format!("{API}/cash_journal/margin_interest_charges/")
}

pub(crate) fn notifications_url(tracker: bool) -> String {
    if tracker {
        format!("{API}/midlands/notifications/notification_tracker/")
    } else {
        format!("{API}/notifications/devices/")
    }
}

pub(crate) fn referral_url() -> String {
    format!("{API}/midlands/referral/")
}

pub(crate) fn stockloan_url() -> String {
    format!("{API}/accounts/stock_loan_payments/")
}

pub(crate) fn interest_url() -> String {
    format!("{API}/accounts/sweeps/")
}

pub(crate) fn subscription_url() -> String {
    format!("{API}/subscription/subscription_fees/")
}

pub(crate) fn wiretransfers_url() -> String {
    format!("{API}/wire/transfers")
}

pub(crate) fn watchlists_url(name: Option<&str>) -> String {
    if name.is_some() {
        format!("{API}/midlands/lists/items/")
    } else {
        format!("{API}/midlands/lists/default/")
    }
}

// --------------------------------- markets ----------------------------------

pub(crate) fn currency_url() -> String {
    format!("{NUMMUS}/currency_pairs/")
}

pub(crate) fn markets_url() -> String {
    format!("{API}/markets/")
}

pub(crate) fn market_hours_url(market: &str, date: &str) -> String {
    format!("{API}/markets/{market}/hours/{date}/")
}

pub(crate) fn movers_sp500_url() -> String {
    format!("{API}/midlands/movers/sp500/")
}

pub(crate) fn get_100_most_popular_url() -> String {
    format!("{API}/midlands/tags/tag/100-most-popular/")
}

pub(crate) fn movers_top_url() -> String {
    format!("{API}/midlands/tags/tag/top-movers/")
}

pub(crate) fn market_category_url(category: &str) -> String {
    format!("{API}/midlands/tags/tag/{category}/")
}

// --------------------------------- options ----------------------------------

pub(crate) fn aggregate_url(account_number: Option<&str>) -> String {
    match account_number {
        Some(n) => format!("{API}/options/aggregate_positions/?account_numbers={n}"),
        None => format!("{API}/options/aggregate_positions/"),
    }
}

/// `chains_url(chain_id)` — upstream resolves the chain id from a symbol.
pub(crate) fn chains_url(chain_id: &str) -> String {
    format!("{API}/options/chains/{chain_id}/")
}

pub(crate) fn option_historicals_url(id: &str) -> String {
    format!("{API}/marketdata/options/historicals/{id}/")
}

pub(crate) fn option_instruments_url(id: Option<&str>) -> String {
    match id {
        Some(id) => format!("{API}/options/instruments/{id}/"),
        None => format!("{API}/options/instruments/"),
    }
}

pub(crate) fn option_orders_url(
    order_id: Option<&str>,
    account_number: Option<&str>,
    start_date: Option<&str>,
) -> String {
    let mut url = format!("{API}/options/orders/");
    if let Some(id) = order_id {
        url.push_str(&format!("{id}/"));
    }
    append_order_query(&mut url, account_number, start_date);
    url
}

pub(crate) fn option_positions_url(account_number: Option<&str>) -> String {
    match account_number {
        Some(n) => format!("{API}/options/positions/?account_numbers={n}"),
        None => format!("{API}/options/positions/"),
    }
}

pub(crate) fn marketdata_options_url() -> String {
    format!("{API}/marketdata/options/")
}

pub(crate) fn marketdata_quotes_url(id: &str) -> String {
    format!("{API}/marketdata/quotes/{id}/")
}

pub(crate) fn marketdata_pricebook_url(id: &str) -> String {
    format!("{API}/marketdata/pricebook/snapshots/{id}/")
}

// ---------------------------------- crypto ----------------------------------

pub(crate) fn order_crypto_url() -> String {
    format!("{NUMMUS}/orders/")
}

pub(crate) fn crypto_account_url() -> String {
    format!("{NUMMUS}/accounts/")
}

pub(crate) fn crypto_currency_pairs_url() -> String {
    format!("{NUMMUS}/currency_pairs/")
}

pub(crate) fn crypto_quote_url(id: &str) -> String {
    format!("{API}/marketdata/forex/quotes/{id}/")
}

pub(crate) fn crypto_holdings_url() -> String {
    format!("{NUMMUS}/holdings/")
}

pub(crate) fn crypto_historical_url(id: &str) -> String {
    format!("{API}/marketdata/forex/historicals/{id}/")
}

pub(crate) fn crypto_orders_url(order_id: Option<&str>) -> String {
    match order_id {
        Some(id) => format!("{NUMMUS}/orders/{id}/"),
        None => format!("{NUMMUS}/orders/"),
    }
}

pub(crate) fn crypto_cancel_url(id: &str) -> String {
    format!("{NUMMUS}/orders/{id}/cancel/")
}

// ---------------------------------- orders ----------------------------------

pub(crate) fn cancel_url(order_id: &str) -> String {
    format!("{API}/orders/{order_id}/cancel/")
}

pub(crate) fn option_cancel_url(id: &str) -> String {
    format!("{API}/options/orders/{id}/cancel/")
}

pub(crate) fn orders_url(
    order_id: Option<&str>,
    account_number: Option<&str>,
    start_date: Option<&str>,
) -> String {
    let mut url = format!("{API}/orders/");
    if let Some(id) = order_id {
        url.push_str(&format!("{id}/"));
    }
    append_order_query(&mut url, account_number, start_date);
    url
}

// --------------------------------- indexes ----------------------------------

/// Index-option underlyings (SPX/NDX/...) resolve via `/indexes/`, not `/instruments/`.
pub(crate) fn indexes_url() -> String {
    format!("{API}/indexes/")
}

/// Market-data quote for an index underlying (`get_index_quote_by_id`).
pub(crate) fn marketdata_index_quotes_url(id: &str) -> String {
    format!("{API}/marketdata/indexes/values/v1/{id}/")
}

// --------------------------------- tax lots ----------------------------------

pub(crate) fn tax_lots_open_url(account_number: &str, instrument_id: &str) -> String {
    format!("{API}/tax_lots/open/{account_number}/{instrument_id}/")
}

pub(crate) fn tax_lots_selected_url(order_id: &str) -> String {
    format!("{API}/tax_lots/order/{order_id}/selected/")
}

pub(crate) fn tax_lots_closed_url(order_id: &str) -> String {
    format!("{API}/tax_lots/order/{order_id}/closed/")
}

// --------------------------------- futures -----------------------------------

pub(crate) fn futures_contract_url(symbol: &str) -> String {
    format!("{API}/arsenal/v1/futures/contracts/symbol/{symbol}")
}

pub(crate) fn futures_quotes_url() -> String {
    format!("{API}/marketdata/futures/quotes/v1/")
}

pub(crate) fn futures_orders_url(account_id: &str) -> String {
    format!("{API}/ceres/v1/accounts/{account_id}/orders")
}

pub(crate) fn futures_account_url() -> String {
    format!("{API}/ceres/v1/accounts/")
}

// --------------------------- recurring investments ---------------------------

const BONFIRE: &str = "https://bonfire.robinhood.com";

pub(crate) fn recurring_schedules_url(
    account_number: Option<&str>,
    schedule_id: Option<&str>,
    asset_types: &[&str],
) -> String {
    let base = format!("{BONFIRE}/recurring_schedules/");
    if let Some(id) = schedule_id {
        return format!("{base}{id}/");
    }
    if !asset_types.is_empty() {
        let params = asset_types
            .iter()
            .map(|t| format!("asset_types={t}"))
            .collect::<Vec<_>>()
            .join("&");
        return format!("{base}?{params}");
    }
    if let Some(account) = account_number {
        return format!("{base}?account_number={account}");
    }
    base
}

pub(crate) fn next_investment_date_url(frequency: &str, start_date: &str) -> String {
    format!(
        "{BONFIRE}/recurring_schedules/equity/next_investment_date/?frequency={frequency}&start_date={start_date}"
    )
}

/// Appends `?account_numbers=..&updated_at[gte]=..` like upstream `orders_url`.
fn append_order_query(url: &mut String, account_number: Option<&str>, start_date: Option<&str>) {
    let mut parts: Vec<String> = Vec::new();
    if let Some(n) = account_number {
        parts.push(format!("account_numbers={n}"));
    }
    if let Some(d) = start_date {
        parts.push(format!("updated_at[gte]={d}"));
    }
    for (i, part) in parts.iter().enumerate() {
        url.push(if i == 0 { '?' } else { '&' });
        url.push_str(part);
    }
}
