//! `stocks.py` — quotes, fundamentals, instruments, historicals, news, ...

use serde::Deserialize;

use crate::client::Client;
use crate::error::Result;
use crate::historicals::{Bounds, Interval, Span, validate_stock_historicals};
use crate::models::{
    Earnings, Event, Fundamentals, Historical, Instrument, News, Pricebook, Quote, Ratings, Split,
};
use crate::urls::{
    earnings_url, events_url, fundamentals_url, historicals_url, instruments_url,
    marketdata_index_quotes_url, marketdata_pricebook_url, marketdata_quotes_url, news_url,
    quotes_url, ratings_url, splits_url,
};
use crate::util::{error_ticker_does_not_exist, inputs_to_set, normalize_symbol};

#[derive(Deserialize)]
struct HistoricalSeries {
    #[serde(default)]
    symbol: Option<String>,
    #[serde(default)]
    historicals: Vec<Historical>,
}

impl Client {
    /// Price quotes for one or more tickers. Invalid tickers are skipped.
    pub async fn get_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>> {
        let symbols = inputs_to_set(symbols);
        let joined = symbols.join(",");
        self.get_results(&quotes_url(), &[("symbols", &joined)]).await
    }

    /// Fundamental data for one or more tickers. Invalid tickers are skipped;
    /// the originating `symbol` is filled in on each result.
    pub async fn get_fundamentals(&self, symbols: &[&str]) -> Result<Vec<Fundamentals>> {
        let symbols = inputs_to_set(symbols);
        let joined = symbols.join(",");
        let data = self
            .get_results_optional::<Fundamentals>(&fundamentals_url(), &[("symbols", &joined)])
            .await?;
        let mut out = Vec::new();
        for (i, item) in data.into_iter().enumerate() {
            match item {
                Some(mut f) => {
                    f.symbol = symbols.get(i).cloned();
                    out.push(f);
                }
                None => log::warn!(
                    "{}",
                    error_ticker_does_not_exist(symbols.get(i).map(String::as_str).unwrap_or(""))
                ),
            }
        }
        Ok(out)
    }

    /// Market instrument data (id, name, listing date, ...) for tickers.
    pub async fn get_instruments_by_symbols(&self, symbols: &[&str]) -> Result<Vec<Instrument>> {
        let symbols = inputs_to_set(symbols);
        let mut out = Vec::new();
        for symbol in &symbols {
            match self
                .get_indexzero::<Instrument>(&instruments_url(), &[("symbol", symbol)])
                .await?
            {
                Some(inst) => out.push(inst),
                None => log::warn!("{}", error_ticker_does_not_exist(symbol)),
            }
        }
        Ok(out)
    }

    /// Instrument data for a single instrument url.
    pub async fn get_instrument_by_url(&self, url: &str) -> Result<Instrument> {
        self.get_regular(url, &[]).await
    }

    /// Latest price string per ticker.
    ///
    /// * `price_type` — `Some("ask_price")` / `Some("bid_price")` forces that
    ///   side (and ignores `include_extended_hours`); `None` returns the last
    ///   trade price (extended-hours when available and `include_extended_hours`).
    pub async fn get_latest_price(
        &self,
        symbols: &[&str],
        price_type: Option<&str>,
        include_extended_hours: bool,
    ) -> Result<Vec<Option<String>>> {
        let quotes = self.get_quotes(symbols).await?;
        let mut prices = Vec::with_capacity(quotes.len());
        for item in quotes {
            let price = match price_type {
                Some("ask_price") => item.ask_price,
                Some("bid_price") => item.bid_price,
                _ => {
                    if item.last_extended_hours_trade_price.is_none() || !include_extended_hours {
                        item.last_trade_price
                    } else {
                        item.last_extended_hours_trade_price
                    }
                }
            };
            prices.push(price);
        }
        Ok(prices)
    }

    /// The simple (or full) name of a stock by ticker. Empty string if unknown.
    pub async fn get_name_by_symbol(&self, symbol: &str) -> Result<String> {
        let symbol = normalize_symbol(symbol);
        let inst = self
            .get_indexzero::<Instrument>(&instruments_url(), &[("symbol", &symbol)])
            .await?;
        Ok(inst.map(name_of_instrument).unwrap_or_default())
    }

    /// The simple (or full) name of a stock by instrument url. Empty if unknown.
    pub async fn get_name_by_url(&self, url: &str) -> Result<String> {
        let inst: Instrument = self.get_regular(url, &[]).await?;
        Ok(name_of_instrument(inst))
    }

    /// The ticker symbol for an instrument url. Empty string if unknown.
    pub async fn get_symbol_by_url(&self, url: &str) -> Result<String> {
        let inst: Instrument = self.get_regular(url, &[]).await?;
        Ok(inst.symbol.unwrap_or_default())
    }

    /// Analyst buy/hold/sell ratings for a stock.
    pub async fn get_ratings(&self, symbol: &str) -> Result<Ratings> {
        let id = self.id_for_stock(symbol).await?;
        self.get_regular(&ratings_url(&id), &[]).await
    }

    /// Corporate/position events tied to a stock the user owns.
    pub async fn get_events(&self, symbol: &str) -> Result<Vec<Event>> {
        let id = self.id_for_stock(symbol).await?;
        self.get_results(&events_url(), &[("equity_instrument_id", &id)])
            .await
    }

    /// Earnings per financial quarter.
    pub async fn get_earnings(&self, symbol: &str) -> Result<Vec<Earnings>> {
        let symbol = normalize_symbol(symbol);
        self.get_results(&earnings_url(), &[("symbol", &symbol)]).await
    }

    /// News stories for a stock.
    pub async fn get_news(&self, symbol: &str) -> Result<Vec<News>> {
        let symbol = normalize_symbol(symbol);
        self.get_results(&news_url(&symbol), &[]).await
    }

    /// Stock split history (date, divisor, multiplier).
    pub async fn get_splits(&self, symbol: &str) -> Result<Vec<Split>> {
        let id = self.id_for_stock(symbol).await?;
        self.get_results(&splits_url(&id), &[]).await
    }

    /// Searches for instruments whose data matches a keyword query.
    pub async fn find_instrument_data(&self, query: &str) -> Result<Vec<Instrument>> {
        self.get_paginated(&instruments_url(), &[("query", query)]).await
    }

    /// Historical price buckets for one or more tickers.
    ///
    /// Robinhood only serves certain interval/span pairings (finer intervals
    /// require shorter spans); invalid combinations are rejected before the
    /// request. See [`Interval::stock_spans`](crate::Interval::stock_spans).
    pub async fn get_stock_historicals(
        &self,
        symbols: &[&str],
        interval: Interval,
        span: Span,
        bounds: Bounds,
    ) -> Result<Vec<Historical>> {
        validate_stock_historicals(interval, span, bounds)?;
        let symbols = inputs_to_set(symbols);
        let joined = symbols.join(",");
        let series: Vec<HistoricalSeries> = self
            .get_results(
                &historicals_url(),
                &[
                    ("symbols", &joined),
                    ("interval", interval.as_str()),
                    ("span", span.as_str()),
                    ("bounds", bounds.as_str()),
                ],
            )
            .await?;
        let mut out = Vec::new();
        for s in series {
            let symbol = s.symbol;
            for mut h in s.historicals {
                h.symbol = symbol.clone();
                out.push(h);
            }
        }
        Ok(out)
    }

    /// Basic quote by Robinhood stock id.
    pub async fn get_stock_quote_by_id(&self, stock_id: &str) -> Result<Quote> {
        self.get_regular(&marketdata_quotes_url(stock_id), &[]).await
    }

    /// Basic quote by ticker symbol.
    pub async fn get_stock_quote_by_symbol(&self, symbol: &str) -> Result<Quote> {
        let id = self.id_for_stock(symbol).await?;
        self.get_stock_quote_by_id(&id).await
    }

    /// Market-data quote for an index-option underlying (SPX, NDX, ...).
    ///
    /// Resolve the id with [`Client::id_for_stock`] for an index symbol.
    pub async fn get_index_quote_by_id(&self, stock_id: &str) -> Result<Quote> {
        self.get_regular(&marketdata_index_quotes_url(stock_id), &[]).await
    }

    /// Level II pricebook by Robinhood stock id (Gold subscribers only).
    pub async fn get_pricebook_by_id(&self, stock_id: &str) -> Result<Pricebook> {
        self.get_regular(&marketdata_pricebook_url(stock_id), &[]).await
    }

    /// Level II pricebook by ticker symbol (Gold subscribers only).
    pub async fn get_pricebook_by_symbol(&self, symbol: &str) -> Result<Pricebook> {
        let id = self.id_for_stock(symbol).await?;
        self.get_pricebook_by_id(&id).await
    }
}

/// Returns `simple_name` when present and non-empty, otherwise `name`.
fn name_of_instrument(inst: Instrument) -> String {
    match inst.simple_name {
        Some(s) if !s.is_empty() => s,
        _ => inst.name.unwrap_or_default(),
    }
}
