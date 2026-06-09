//! Live, **read-only** integration tests against the real Robinhood API.
//!
//! These are ignored by default — they make real network calls and need real
//! credentials in `test_credentials.toml`. None of them place, modify, or cancel
//! orders, or move money; they only read account and market data.
//!
//! Fill in `test_credentials.toml`, then run:
//!
//! ```text
//! cargo test --test live -- --ignored --nocapture
//! ```
//!
//! All tests share one logged-in client (login happens once, via a process-wide
//! `OnceLock`), so the suite hits the auth server a single time.

use std::future::Future;
use std::sync::OnceLock;

use robinhood_rs::{Bounds, Client, Interval, LoginOptions, Span};
use tokio::runtime::Runtime;

/// Reads `test_credentials.toml` into [`LoginOptions`]. Returns `None` if the
/// file is missing or username/password are blank.
fn load_options() -> Option<LoginOptions> {
    let content = std::fs::read_to_string("test_credentials.toml").ok()?;
    let value: toml::Value = toml::from_str(&content).ok()?;
    let rh = value.get("robinhood")?;

    let username = rh.get("username")?.as_str()?.trim().to_string();
    let password = rh.get("password")?.as_str()?.to_string();
    if username.is_empty() || password.is_empty() {
        return None;
    }

    let mut opts = LoginOptions::new(username, password);
    if let Some(s) = rh.get("totp_secret").and_then(|v| v.as_str())
        && !s.trim().is_empty()
    {
        opts = opts.totp_secret(s.trim());
    }
    if let Some(s) = rh.get("mfa_code").and_then(|v| v.as_str())
        && !s.trim().is_empty()
    {
        opts = opts.mfa_code(s.trim());
    }
    if let Some(b) = rh.get("store_session").and_then(|v| v.as_bool()) {
        opts = opts.store_session(b);
    }
    if let Some(n) = rh.get("expires_in").and_then(|v| v.as_integer()) {
        opts = opts.expires_in(n as u64);
    }
    if let Some(s) = rh.get("scope").and_then(|v| v.as_str()) {
        opts = opts.scope(s);
    }
    Some(opts)
}

/// Reads `[test] symbols` from the credentials file (default: AAPL/MSFT/TSLA).
fn test_symbols() -> Vec<String> {
    let symbols = std::fs::read_to_string("test_credentials.toml")
        .ok()
        .and_then(|c| toml::from_str::<toml::Value>(&c).ok())
        .and_then(|v| {
            v.get("test")
                .and_then(|t| t.get("symbols"))
                .and_then(|s| s.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect::<Vec<_>>()
                })
        });
    match symbols {
        Some(v) if !v.is_empty() => v,
        _ => vec!["AAPL".into(), "MSFT".into(), "TSLA".into()],
    }
}

/// A process-wide runtime + logged-in client. Login runs exactly once.
fn shared() -> &'static (Runtime, Client) {
    static SHARED: OnceLock<(Runtime, Client)> = OnceLock::new();
    SHARED.get_or_init(|| {
        let _ = env_logger::builder()
            .parse_filters("info")
            .is_test(false)
            .try_init();
        let opts = load_options()
            .expect("fill in [robinhood] username/password in test_credentials.toml first");
        let rt = Runtime::new().expect("failed to build tokio runtime");
        // `Client::new()` uses the minimal upstream identity by default (browser
        // impersonation gets login rejected). RH_BROWSER_HEADERS forces the
        // browser identity for diagnostics.
        let client = if std::env::var("RH_BROWSER_HEADERS").is_ok() {
            Client::builder().browser_headers().build()
        } else {
            Client::new()
        };
        rt.block_on(client.login(opts)).expect("login failed");
        (rt, client)
    })
}

/// Runs an async closure against the shared logged-in client.
fn with_client<F, Fut, T>(f: F) -> T
where
    F: FnOnce(&'static Client) -> Fut,
    Fut: Future<Output = T>,
{
    let (rt, rh) = shared();
    rt.block_on(f(rh))
}

/// Borrows a `Vec<String>` as `Vec<&str>`.
fn refs(symbols: &[String]) -> Vec<&str> {
    symbols.iter().map(String::as_str).collect()
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_login() {
    with_client(|rh| async move {
        assert!(rh.is_logged_in().await, "client reports not logged in");
        let profile = rh.load_user_profile().await.expect("load_user_profile");
        println!(
            "authenticated as username={:?}, email={:?}",
            profile.username, profile.email
        );
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_profiles() {
    with_client(|rh| async move {
        let account = rh.load_account_profile(None).await.expect("load_account_profile");
        println!("account_number={:?}, buying_power={:?}", account.account_number, account.buying_power);
        rh.load_basic_profile().await.expect("load_basic_profile");
        rh.load_investment_profile().await.expect("load_investment_profile");
        let portfolio = rh.load_portfolio_profile(None).await.expect("load_portfolio_profile");
        println!("equity={:?}", portfolio.equity);
        rh.load_security_profile().await.expect("load_security_profile");
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_account() {
    with_client(|rh| async move {
        let positions = rh.get_all_positions().await.expect("get_all_positions");
        let open = rh.get_open_stock_positions(None).await.expect("get_open_stock_positions");
        println!("positions: {} total, {} open", positions.len(), open.len());

        // phoenix.robinhood.com TLS-fingerprints at its edge and rejects
        // non-browser clients (rustls AND Windows SChannel/curl both fail), so
        // treat a transport failure here as a skip rather than a test failure.
        match rh.load_phoenix_account().await {
            Ok(_) => println!("phoenix account: ok"),
            Err(robinhood_rs::Error::Http(e)) => {
                eprintln!("WARN: load_phoenix_account skipped (phoenix TLS rejection): {e}")
            }
            Err(e) => panic!("load_phoenix_account: {e}"),
        }

        let dividends = rh.get_dividends().await.expect("get_dividends");
        let total = rh.get_total_dividends().await.expect("get_total_dividends");
        println!("dividends: {} payments, total ${total:.2}", dividends.len());

        let holdings = rh.build_holdings(false).await.expect("build_holdings");
        println!("holdings: {} tickers", holdings.len());
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_market_data() {
    with_client(|rh| async move {
        let symbols = test_symbols();
        let s = refs(&symbols);

        let quotes = rh.get_quotes(&s).await.expect("get_quotes");
        assert!(!quotes.is_empty(), "expected at least one quote");
        for q in &quotes {
            println!("{:?}: last={:?}", q.symbol, q.last_trade_price);
        }

        rh.get_fundamentals(&s).await.expect("get_fundamentals");
        rh.get_instruments_by_symbols(&s).await.expect("get_instruments_by_symbols");
        rh.get_latest_price(&s, None, true).await.expect("get_latest_price");
        rh.get_stock_historicals(&s, Interval::Day, Span::Week, Bounds::Regular)
            .await
            .expect("get_stock_historicals");

        let first = &symbols[0];
        rh.get_ratings(first).await.expect("get_ratings");
        rh.get_news(first).await.expect("get_news");
        rh.get_earnings(first).await.expect("get_earnings");
        rh.get_splits(first).await.expect("get_splits");
        let name = rh.get_name_by_symbol(first).await.expect("get_name_by_symbol");
        println!("{first} -> {name}");
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_markets() {
    with_client(|rh| async move {
        let markets = rh.get_markets().await.expect("get_markets");
        assert!(!markets.is_empty(), "expected at least one market");
        println!("markets: {}", markets.len());

        if let Some(mic) = markets.iter().find_map(|m| m.mic.as_deref()) {
            let hours = rh.get_market_today_hours(mic).await.expect("get_market_today_hours");
            println!(
                "{mic} trading day: {:?}, open right now: {}, hours: {:?}..{:?}",
                hours.is_open,
                hours.is_open_now(),
                hours.opens_at,
                hours.closes_at
            );
            let open_now = rh.is_market_open_now(mic).await.expect("is_market_open_now");
            println!("is_market_open_now({mic}) = {open_now}");
        }

        let halted = rh.is_trading_halted("AAPL").await.expect("is_trading_halted");
        println!("AAPL trading halted: {halted}");

        let pairs = rh.get_currency_pairs().await.expect("get_currency_pairs");
        println!("currency pairs: {}", pairs.len());
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_options() {
    with_client(|rh| async move {
        let symbols = test_symbols();
        let chain = rh.get_chains(&symbols[0]).await.expect("get_chains");
        println!(
            "{} chain: {} expirations",
            symbols[0],
            chain.expiration_dates.len()
        );

        rh.get_open_option_positions(None).await.expect("get_open_option_positions");
        rh.get_all_option_positions(None).await.expect("get_all_option_positions");
        rh.get_aggregate_positions(None).await.expect("get_aggregate_positions");
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_crypto() {
    with_client(|rh| async move {
        let pairs = rh.get_crypto_currency_pairs().await.expect("get_crypto_currency_pairs");
        assert!(!pairs.is_empty(), "expected at least one crypto pair");
        println!("crypto pairs: {}", pairs.len());

        if rh.get_crypto_info("BTC").await.expect("get_crypto_info").is_some() {
            let quote = rh.get_crypto_quote("BTC").await.expect("get_crypto_quote");
            println!("BTC mark={:?}", quote.mark_price);
        }

        let positions = rh.get_crypto_positions().await.expect("get_crypto_positions");
        println!("crypto positions: {}", positions.len());
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_orders_read_only() {
    with_client(|rh| async move {
        let stock = rh.get_all_stock_orders(None, None).await.expect("get_all_stock_orders");
        let open_stock = rh.get_all_open_stock_orders(None).await.expect("get_all_open_stock_orders");
        let option = rh.get_all_option_orders(None, None).await.expect("get_all_option_orders");
        let crypto = rh.get_all_crypto_orders().await.expect("get_all_crypto_orders");
        println!(
            "orders — stock: {} ({} open), option: {}, crypto: {}",
            stock.len(),
            open_stock.len(),
            option.len(),
            crypto.len()
        );
    });
}

#[test]
#[ignore = "live: hits the real Robinhood API; needs a filled-in test_credentials.toml"]
fn live_watchlists() {
    with_client(|rh| async move {
        let watchlists = rh.get_all_watchlists().await.expect("get_all_watchlists");
        println!("watchlists: {}", watchlists.len());
    });
}
