//! Blocking example: log in and print current holdings.
//!
//! ```text
//! RH_USER=you@example.com RH_PASS=secret cargo run --example blocking_holdings
//! ```

use robinhood_rs::{LoginOptions, blocking};

fn main() -> robinhood_rs::Result<()> {
    let user = std::env::var("RH_USER").expect("set RH_USER");
    let pass = std::env::var("RH_PASS").expect("set RH_PASS");

    let rh = blocking::Client::new()?;
    rh.login(LoginOptions::new(user, pass))?;

    let holdings = rh.build_holdings(false)?;
    for (symbol, holding) in &holdings {
        println!(
            "{symbol:>6}  qty={}  equity={}  change%={}",
            holding.quantity, holding.equity, holding.percent_change,
        );
    }
    Ok(())
}
