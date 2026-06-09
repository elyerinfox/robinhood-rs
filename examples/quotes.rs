//! Async example: log in and print a few quotes.
//!
//! ```text
//! RH_USER=you@example.com RH_PASS=secret cargo run --example quotes
//! ```

use robinhood_rs::{Client, LoginOptions};

#[tokio::main]
async fn main() -> robinhood_rs::Result<()> {
    let user = std::env::var("RH_USER").expect("set RH_USER");
    let pass = std::env::var("RH_PASS").expect("set RH_PASS");

    let rh = Client::new();
    rh.login(LoginOptions::new(user, pass)).await?;

    for quote in rh.get_quotes(&["AAPL", "MSFT", "TSLA"]).await? {
        println!(
            "{:>6}  last={:?}  bid={:?}  ask={:?}",
            quote.symbol.unwrap_or_default(),
            quote.last_trade_price,
            quote.bid_price,
            quote.ask_price,
        );
    }
    Ok(())
}
