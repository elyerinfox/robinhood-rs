# robinhood-rs

A Rust port of the
[`robin_stocks_v2`](https://github.com/DhruvaBansal00/robin_stocks_v2) Robinhood
API (the maintained fork of the now-deprecated
[`robin_stocks`](https://github.com/jmfernandes/robin_stocks)). It mirrors the
upstream Python surface — authentication, profiles, accounts, stocks, markets,
options, crypto, orders, **futures**, **recurring investments**, **tax lots**,
**index options**, and CSV export — with idiomatic Rust ergonomics:

- **Async-first** ([`Client`]) built on `reqwest` + `tokio`, plus an optional
  **blocking facade** ([`blocking::Client`]) for synchronous code.
- **Fully typed responses** — every endpoint deserializes into a struct in
  [`models`]. Robinhood serializes many numbers as strings, so those fields stay
  `String`; every struct also carries a flattened `extra` catch-all so
  newly-added or undocumented fields are preserved and never break parsing.
- **No global state** — login status and the auth token live inside the client.

> ⚠️ Unofficial. Robinhood has no public API; endpoints can change without
> notice. Use at your own risk, and never commit credentials.

## Quick start

### Async

```rust,no_run
use robinhood_rs::{Client, LoginOptions};

#[tokio::main]
async fn main() -> robinhood_rs::Result<()> {
    let rh = Client::new();
    rh.login(LoginOptions::new("you@example.com", "password")).await?;

    for q in rh.get_quotes(&["AAPL", "MSFT"]).await? {
        println!("{:?}: {:?}", q.symbol, q.last_trade_price);
    }
    Ok(())
}
```

### Blocking

```rust,no_run
use robinhood_rs::{blocking, LoginOptions};

fn main() -> robinhood_rs::Result<()> {
    let rh = blocking::Client::new()?;
    rh.login(LoginOptions::new("you@example.com", "password"))?;
    let holdings = rh.build_holdings(false)?;
    println!("{holdings:#?}");
    Ok(())
}
```

Run the examples with credentials in the environment:

```text
RH_USER=you@example.com RH_PASS=secret cargo run --example quotes
RH_USER=you@example.com RH_PASS=secret cargo run --example blocking_holdings
```

## Authentication

[`LoginOptions`] is a builder mirroring `robin_stocks.login`:

```rust,no_run
use robinhood_rs::LoginOptions;

let opts = LoginOptions::new("you@example.com", "password")
    .mfa_code("123456")        // TOTP authenticator code, if you use one
    .store_session(true)       // persist the token to ~/.tokens/robinhood.json
    .expires_in(86_400);
```

- **Device/SMS/email verification** ("sheriff" workflow) is handled
  automatically. App-approval prompts are polled; SMS/email challenges are read
  from stdin if no `mfa_code` was supplied.
- **Session persistence** writes a JSON token file (the Rust equivalent of
  robin_stocks' Python pickle) and reuses it on the next run.

## Request identity (headers)

By **default** the client sends the minimal upstream `robin_stocks` header set
(`User-Agent: *`, no `Origin`/`Referer`/`sec-*`). This is what logs in reliably.

There's also an opt-in **browser-impersonation** mode (Chrome `User-Agent`,
`sec-ch-ua*`, `sec-fetch-*`, `Origin`/`Referer`, ...) that makes requests look
like the web client:

```rust,no_run
use robinhood_rs::Client;

let rh = Client::builder()
    .browser_headers()                 // opt into Chrome impersonation
    .timezone("America/Los_Angeles")
    .build();
```

> ⚠️ **Don't use `browser_headers()` to log in.** Robinhood's anti-bot detects
> "claims Chrome but isn't" (a non-Chrome TLS fingerprint behind a Chrome
> `User-Agent`) and rejects the login with a *fake*
> `"Unable to log in with provided credentials"`. Log in with the default
> minimal identity; only consider browser headers for data requests once you
> already have a valid cached session.

## Logging in & device verification

A first login from a new device triggers Robinhood's verification ("sheriff")
flow. The challenge is usually a **device approval** — `login()` polls while you
tap **Approve** in the Robinhood app (SMS/email codes are read from stdin, or
supply a TOTP secret via [`LoginOptions::totp_secret`]). Once it succeeds the
session token is cached under `~/.tokens/`, so later runs skip verification.

## Cargo features

| Feature    | Default | Description                                              |
|------------|---------|----------------------------------------------------------|
| `blocking` | yes     | Synchronous facade `robinhood_rs::blocking`.             |
| `export`   | yes     | CSV export of stock/option/crypto order history (`csv`). |

```toml
[dependencies]
robinhood-rs = { version = "0.1", default-features = false } # async only
```

## License

MIT
