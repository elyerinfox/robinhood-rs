//! A synchronous facade over the async [`crate::Client`].
//!
//! [`blocking::Client`](Client) owns a current-thread Tokio runtime and exposes
//! the exact same method surface as the async client, each call driven to
//! completion with `block_on`. Use it from synchronous code (scripts, CLIs)
//! where you don't want to manage an async runtime yourself.
//!
//! ```no_run
//! # fn run() -> robinhood_rs::Result<()> {
//! use robinhood_rs::{blocking, LoginOptions};
//!
//! let rh = blocking::Client::new()?;
//! rh.login(LoginOptions::new("user@example.com", "password"))?;
//! let quotes = rh.get_quotes(&["AAPL", "MSFT"])?;
//! # Ok(())
//! # }
//! ```

#[cfg(feature = "export")]
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use tokio::runtime::Runtime;

use crate::error::Result;
use crate::historicals::{Bounds, Interval, Span};
use crate::models::*;

/// A synchronous Robinhood client (blocking facade over [`crate::Client`]).
pub struct Client {
    inner: crate::Client,
    rt: Runtime,
}

impl Client {
    /// Builds a new blocking client with browser-like default headers.
    pub fn new() -> Result<Self> {
        Ok(Client {
            inner: crate::Client::new(),
            rt: build_runtime()?,
        })
    }

    /// Wraps an existing async [`crate::Client`] (e.g. one made with a
    /// [`ClientBuilder`](crate::ClientBuilder)) in a blocking facade.
    pub fn from_async(inner: crate::Client) -> Result<Self> {
        Ok(Client {
            inner,
            rt: build_runtime()?,
        })
    }

    /// Borrows the underlying async client.
    pub fn inner(&self) -> &crate::Client {
        &self.inner
    }

    /// Whether the client is logged in.
    pub fn is_logged_in(&self) -> bool {
        self.rt.block_on(self.inner.is_logged_in())
    }

    /// Synchronous version of [`Client::get_dividends_by_instrument`](crate::Client::get_dividends_by_instrument)
    /// (the async client's method is already synchronous).
    pub fn get_dividends_by_instrument(
        &self,
        instrument: &str,
        dividend_data: &[Dividend],
    ) -> Option<DividendSummary> {
        self.inner.get_dividends_by_instrument(instrument, dividend_data)
    }

    /// Recent day trades. See [`Client::get_day_trades`](crate::Client::get_day_trades).
    #[deprecated(
        since = "0.1.0",
        note = "the Pattern Day Trader (PDT) requirement was lifted; day-trade tracking is obsolete and this endpoint may no longer return data"
    )]
    #[allow(deprecated)]
    pub fn get_day_trades(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_day_trades())
    }
}

fn build_runtime() -> Result<Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(crate::Error::from)
}

/// Generates a blocking wrapper for each async method, forwarding to `block_on`.
macro_rules! blocking_api {
    ($($name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty;)*) => {
        impl Client {
            $(
                #[allow(clippy::too_many_arguments)]
                pub fn $name(&self, $($arg: $ty),*) -> $ret {
                    self.rt.block_on(self.inner.$name($($arg),*))
                }
            )*
        }
    };
}

blocking_api! {
    // authentication
    login(options: LoginOptions) -> Result<LoginResponse>;
    logout() -> Result<()>;

    // id helpers
    id_for_stock(symbol: &str) -> Result<String>;
    id_for_chain(symbol: &str) -> Result<String>;
    id_for_group(symbol: &str) -> Result<String>;
    id_for_option(symbol: &str, expiration_date: &str, strike: &str, option_type: &str) -> Result<String>;

    // profiles
    load_account_profile(account_number: Option<&str>) -> Result<AccountProfile>;
    load_basic_profile() -> Result<BasicProfile>;
    load_investment_profile() -> Result<InvestmentProfile>;
    load_portfolio_profile(account_number: Option<&str>) -> Result<PortfolioProfile>;
    load_security_profile() -> Result<SecurityProfile>;
    load_user_profile() -> Result<UserProfile>;

    // stocks
    get_quotes(symbols: &[&str]) -> Result<Vec<Quote>>;
    get_fundamentals(symbols: &[&str]) -> Result<Vec<Fundamentals>>;
    get_instruments_by_symbols(symbols: &[&str]) -> Result<Vec<Instrument>>;
    get_instrument_by_url(url: &str) -> Result<Instrument>;
    get_latest_price(symbols: &[&str], price_type: Option<&str>, include_extended_hours: bool) -> Result<Vec<Option<String>>>;
    get_name_by_symbol(symbol: &str) -> Result<String>;
    get_name_by_url(url: &str) -> Result<String>;
    get_symbol_by_url(url: &str) -> Result<String>;
    get_ratings(symbol: &str) -> Result<Ratings>;
    get_events(symbol: &str) -> Result<Vec<Event>>;
    get_earnings(symbol: &str) -> Result<Vec<Earnings>>;
    get_news(symbol: &str) -> Result<Vec<News>>;
    get_splits(symbol: &str) -> Result<Vec<Split>>;
    find_instrument_data(query: &str) -> Result<Vec<Instrument>>;
    get_stock_historicals(symbols: &[&str], interval: Interval, span: Span, bounds: Bounds) -> Result<Vec<Historical>>;
    get_stock_quote_by_id(stock_id: &str) -> Result<Quote>;
    get_stock_quote_by_symbol(symbol: &str) -> Result<Quote>;
    get_pricebook_by_id(stock_id: &str) -> Result<Pricebook>;
    get_pricebook_by_symbol(symbol: &str) -> Result<Pricebook>;

    // markets
    get_top_movers_sp500(direction: &str) -> Result<Vec<Sp500Mover>>;
    get_top_100() -> Result<Vec<Quote>>;
    get_top_movers() -> Result<Vec<Quote>>;
    get_all_stocks_from_market_tag(tag: &str) -> Result<Vec<Quote>>;
    get_markets() -> Result<Vec<Market>>;
    get_market_today_hours(market: &str) -> Result<MarketHours>;
    get_market_next_open_hours(market: &str) -> Result<MarketHours>;
    get_market_next_open_hours_after_date(market: &str, date: &str) -> Result<MarketHours>;
    get_market_hours(market: &str, date: &str) -> Result<MarketHours>;
    get_currency_pairs() -> Result<Vec<CurrencyPair>>;

    // account
    load_phoenix_account() -> Result<PhoenixAccount>;
    get_historical_portfolio(interval: Option<Interval>, span: Span, bounds: Bounds) -> Result<PortfolioHistoricals>;
    get_all_positions() -> Result<Vec<Position>>;
    get_open_stock_positions(account_number: Option<&str>) -> Result<Vec<Position>>;
    get_dividends() -> Result<Vec<Dividend>>;
    get_total_dividends() -> Result<f64>;
    get_notifications() -> Result<Vec<GenericRecord>>;
    get_latest_notification() -> Result<LatestNotification>;
    get_wire_transfers() -> Result<Vec<GenericRecord>>;
    get_margin_calls(symbol: Option<&str>) -> Result<Vec<GenericRecord>>;
    withdrawl_funds_to_bank_account(ach_relationship: &str, amount: f64) -> Result<GenericRecord>;
    deposit_funds_to_robinhood_account(ach_relationship: &str, amount: f64) -> Result<GenericRecord>;
    get_linked_bank_accounts() -> Result<Vec<BankAccount>>;
    get_bank_account_info(id: &str) -> Result<BankAccount>;
    unlink_bank_account(id: &str) -> Result<Value>;
    get_bank_transfers(direction: Option<&str>) -> Result<Vec<GenericRecord>>;
    get_unified_transfers() -> Result<Vec<GenericRecord>>;
    get_card_transactions(card_type: Option<&str>) -> Result<Vec<GenericRecord>>;
    get_stock_loan_payments() -> Result<Vec<GenericRecord>>;
    get_interest_payments() -> Result<Vec<GenericRecord>>;
    get_margin_interest() -> Result<Vec<GenericRecord>>;
    get_subscription_fees() -> Result<Vec<GenericRecord>>;
    get_referrals() -> Result<Vec<GenericRecord>>;
    get_documents() -> Result<Vec<Document>>;
    download_document(url: &str, name: Option<&str>, dir_path: Option<&str>) -> Result<Vec<u8>>;
    download_all_documents(doctype: Option<&str>, dir_path: Option<&str>) -> Result<Vec<Document>>;
    get_all_watchlists() -> Result<Vec<Watchlist>>;
    get_watchlist_by_name(name: &str) -> Result<Vec<Value>>;
    post_symbols_to_watchlist(symbols: &[&str], name: &str) -> Result<Vec<Value>>;
    delete_symbols_from_watchlist(symbols: &[&str], name: &str) -> Result<Vec<Value>>;
    build_holdings(with_dividends: bool) -> Result<Holdings>;
    build_user_profile(account_number: Option<&str>) -> Result<UserAccountSummary>;

    // crypto
    load_crypto_profile() -> Result<CryptoAccount>;
    get_crypto_positions() -> Result<Vec<CryptoPosition>>;
    get_crypto_currency_pairs() -> Result<Vec<CurrencyPair>>;
    get_crypto_info(symbol: &str) -> Result<Option<CurrencyPair>>;
    get_crypto_id(symbol: &str) -> Result<String>;
    get_crypto_quote(symbol: &str) -> Result<CryptoQuote>;
    get_crypto_quote_from_id(id: &str) -> Result<CryptoQuote>;
    get_crypto_historicals(symbol: &str, interval: Interval, span: Span, bounds: Bounds) -> Result<Vec<Historical>>;

    // options
    get_aggregate_positions(account_number: Option<&str>) -> Result<Vec<OptionPosition>>;
    get_aggregate_open_positions(account_number: Option<&str>) -> Result<Vec<OptionPosition>>;
    get_market_options() -> Result<Vec<OptionOrder>>;
    get_all_option_positions(account_number: Option<&str>) -> Result<Vec<OptionPosition>>;
    get_open_option_positions(account_number: Option<&str>) -> Result<Vec<OptionPosition>>;
    get_chains(symbol: &str) -> Result<OptionChain>;
    find_tradable_options(symbol: &str, expiration_date: Option<&str>, strike_price: Option<&str>, option_type: Option<&str>) -> Result<Vec<OptionInstrument>>;
    find_options_by_expiration(symbols: &[&str], expiration_date: &str, option_type: Option<&str>) -> Result<Vec<OptionInstrument>>;
    find_options_by_strike(symbols: &[&str], strike_price: &str, option_type: Option<&str>) -> Result<Vec<OptionInstrument>>;
    find_options_by_expiration_and_strike(symbols: &[&str], expiration_date: &str, strike_price: &str, option_type: Option<&str>) -> Result<Vec<OptionInstrument>>;
    find_options_by_specific_profitability(symbols: &[&str], expiration_date: Option<&str>, strike_price: Option<&str>, option_type: Option<&str>, type_profit: &str, profit_floor: f64, profit_ceiling: f64) -> Result<Vec<OptionInstrument>>;
    get_option_market_data_by_id(id: &str) -> Result<Vec<OptionMarketData>>;
    get_option_market_data(symbols: &[&str], expiration_date: &str, strike_price: &str, option_type: &str) -> Result<Vec<Vec<OptionMarketData>>>;
    get_option_instrument_data_by_id(id: &str) -> Result<OptionInstrument>;
    get_option_instrument_data(symbol: &str, expiration_date: &str, strike_price: &str, option_type: &str) -> Result<OptionInstrument>;
    get_option_historicals(symbol: &str, expiration_date: &str, strike_price: &str, option_type: &str, interval: Interval, span: Span, bounds: Bounds) -> Result<Vec<Historical>>;

    // orders — queries & cancels
    get_all_stock_orders(account_number: Option<&str>, start_date: Option<&str>) -> Result<Vec<StockOrder>>;
    get_all_option_orders(account_number: Option<&str>, start_date: Option<&str>) -> Result<Vec<OptionOrder>>;
    get_all_crypto_orders() -> Result<Vec<CryptoOrder>>;
    get_all_open_stock_orders(account_number: Option<&str>) -> Result<Vec<StockOrder>>;
    get_all_open_option_orders(account_number: Option<&str>) -> Result<Vec<OptionOrder>>;
    get_all_open_crypto_orders() -> Result<Vec<CryptoOrder>>;
    get_stock_order_info(order_id: &str) -> Result<StockOrder>;
    get_option_order_info(order_id: &str) -> Result<OptionOrder>;
    get_crypto_order_info(order_id: &str) -> Result<CryptoOrder>;
    find_stock_orders(filters: &[(&str, &str)]) -> Result<Vec<StockOrder>>;
    cancel_stock_order(order_id: &str) -> Result<Value>;
    cancel_option_order(order_id: &str) -> Result<Value>;
    cancel_crypto_order(order_id: &str) -> Result<Value>;
    cancel_all_stock_orders(account_number: Option<&str>) -> Result<Vec<StockOrder>>;
    cancel_all_option_orders(account_number: Option<&str>) -> Result<Vec<OptionOrder>>;
    cancel_all_crypto_orders() -> Result<Vec<CryptoOrder>>;
    modify_stock_order(order_id: &str, new_stop_price: Option<f64>, new_limit_price: Option<f64>, new_quantity: Option<f64>) -> Result<StockOrder>;
    modify_stop_loss(order_id: &str, new_stop_price: f64) -> Result<StockOrder>;

    // orders — stock placement
    order(symbol: &str, quantity: f64, side: &str, limit_price: Option<f64>, stop_price: Option<f64>, account_number: Option<&str>, time_in_force: &str, extended_hours: bool, market_hours: &str) -> Result<StockOrder>;
    order_buy_market(symbol: &str, quantity: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_buy_fractional_by_quantity(symbol: &str, quantity: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_buy_fractional_by_price(symbol: &str, amount_in_dollars: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool, market_hours: &str) -> Result<StockOrder>;
    order_buy_limit(symbol: &str, quantity: f64, limit_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_buy_stop_loss(symbol: &str, quantity: f64, stop_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_buy_stop_limit(symbol: &str, quantity: f64, limit_price: f64, stop_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_buy_trailing_stop(symbol: &str, quantity: f64, trail_amount: f64, trail_type: &str, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_market(symbol: &str, quantity: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_fractional_by_quantity(symbol: &str, quantity: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool, market_hours: &str) -> Result<StockOrder>;
    order_sell_fractional_by_price(symbol: &str, amount_in_dollars: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_limit(symbol: &str, quantity: f64, limit_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_stop_loss(symbol: &str, quantity: f64, stop_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_stop_limit(symbol: &str, quantity: f64, limit_price: f64, stop_price: f64, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_sell_trailing_stop(symbol: &str, quantity: f64, trail_amount: f64, trail_type: &str, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;
    order_trailing_stop(symbol: &str, quantity: f64, side: &str, trail_amount: f64, trail_type: &str, account_number: Option<&str>, time_in_force: &str, extended_hours: bool) -> Result<StockOrder>;

    // orders — option placement
    order_option_credit_spread(price: f64, symbol: &str, quantity: f64, spread: &[SpreadLeg], time_in_force: &str, account_number: Option<&str>) -> Result<OptionOrder>;
    order_option_debit_spread(price: f64, symbol: &str, quantity: f64, spread: &[SpreadLeg], time_in_force: &str, account_number: Option<&str>) -> Result<OptionOrder>;
    order_option_spread(direction: &str, price: f64, symbol: &str, quantity: f64, spread: &[SpreadLeg], account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;
    order_buy_option_limit(position_effect: &str, credit_or_debit: &str, price: f64, symbol: &str, quantity: f64, expiration_date: &str, strike: &str, option_type: &str, account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;
    order_buy_option_stop_limit(position_effect: &str, credit_or_debit: &str, limit_price: f64, stop_price: f64, symbol: &str, quantity: f64, expiration_date: &str, strike: &str, option_type: &str, account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;
    order_sell_option_limit(position_effect: &str, credit_or_debit: &str, price: f64, symbol: &str, quantity: f64, expiration_date: &str, strike: &str, option_type: &str, account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;
    order_sell_option_stop_limit(position_effect: &str, credit_or_debit: &str, limit_price: f64, stop_price: f64, symbol: &str, quantity: f64, expiration_date: &str, strike: &str, option_type: &str, account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;

    // orders — crypto placement
    order_buy_crypto_by_price(symbol: &str, amount_in_dollars: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_buy_crypto_by_quantity(symbol: &str, quantity: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_buy_crypto_limit(symbol: &str, quantity: f64, limit_price: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_buy_crypto_limit_by_price(symbol: &str, amount_in_dollars: f64, limit_price: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_sell_crypto_by_price(symbol: &str, amount_in_dollars: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_sell_crypto_by_quantity(symbol: &str, quantity: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_sell_crypto_limit(symbol: &str, quantity: f64, limit_price: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_sell_crypto_limit_by_price(symbol: &str, amount_in_dollars: f64, limit_price: f64, time_in_force: &str) -> Result<CryptoOrder>;
    order_crypto(symbol: &str, side: &str, quantity_or_price: f64, amount_in: &str, limit_price: Option<f64>, time_in_force: &str) -> Result<CryptoOrder>;
}

// v2 additions: rate limiting, index options, tax lots, futures, recurring.
blocking_api! {
    enable_rate_limiting(delay: Duration) -> ();
    disable_rate_limiting() -> ();

    get_index_quote_by_id(stock_id: &str) -> Result<Quote>;
    get_open_crypto_positions() -> Result<Vec<CryptoPosition>>;
    is_market_open_now(market: &str) -> Result<bool>;
    is_trading_halted(symbol: &str) -> Result<bool>;

    // tax lots
    get_tax_lots(symbol: &str, account_number: Option<&str>) -> Result<Vec<TaxLot>>;
    get_selected_tax_lots(order_id: &str, account_number: Option<&str>) -> Result<Vec<SelectedTaxLot>>;
    get_closed_tax_lots(order_id: &str, account_number: Option<&str>) -> Result<Vec<ClosedTaxLot>>;
    order_sell_tax_lot(symbol: &str, lots: &[TaxLotSpec], account_number: Option<&str>, time_in_force: &str, extended_hours: bool, market_hours: &str) -> Result<StockOrder>;
    order_sell_option_limit_by_id(position_effect: &str, credit_or_debit: &str, price: f64, quantity: f64, option_id: &str, account_number: Option<&str>, time_in_force: &str) -> Result<OptionOrder>;

    // futures
    id_for_futures_contract(symbol: &str) -> Result<Option<String>>;
    get_futures_contract(symbol: &str) -> Result<Option<FuturesContract>>;
    get_futures_contracts_by_symbols(symbols: &[&str]) -> Result<Vec<FuturesContract>>;
    get_futures_quote(symbol: &str) -> Result<Option<FuturesQuote>>;
    get_futures_quote_by_id(contract_id: &str) -> Result<Option<FuturesQuote>>;
    get_futures_quotes(symbols: &[&str]) -> Result<Vec<FuturesQuote>>;
    get_futures_account_id() -> Result<Option<String>>;
    get_all_futures_orders(account_id: Option<&str>) -> Result<Vec<FuturesOrder>>;
    get_filled_futures_orders(account_id: Option<&str>) -> Result<Vec<FuturesOrder>>;
    get_futures_order_info(order_id: &str, account_id: Option<&str>) -> Result<Option<FuturesOrder>>;
    get_futures_positions(account_id: Option<&str>) -> Result<Vec<Value>>;

    // recurring investments
    get_recurring_investments(account_number: Option<&str>, asset_types: &[&str]) -> Result<Vec<RecurringInvestment>>;
    create_recurring_investment(symbol: &str, amount: f64, frequency: &str, start_date: Option<&str>, account_number: Option<&str>, source_of_funds: &str) -> Result<RecurringInvestment>;
    update_recurring_investment(schedule_id: &str, amount: Option<f64>, frequency: Option<&str>, state: Option<&str>, start_date: Option<&str>) -> Result<RecurringInvestment>;
    cancel_recurring_investment(schedule_id: &str) -> Result<RecurringInvestment>;
    get_next_investment_date(frequency: &str, start_date: Option<&str>) -> Result<NextInvestmentDate>;
}

#[cfg(feature = "export")]
blocking_api! {
    export_completed_stock_orders(dir_path: &str, file_name: Option<&str>) -> Result<PathBuf>;
    export_completed_crypto_orders(dir_path: &str, file_name: Option<&str>) -> Result<PathBuf>;
    export_completed_option_orders(dir_path: &str, file_name: Option<&str>) -> Result<PathBuf>;
}
