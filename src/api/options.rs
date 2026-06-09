//! `options.py` — option positions, chains, tradable options, market data.

use serde::Deserialize;
use serde_json::Value;

use crate::client::Client;
use crate::error::Result;
use crate::historicals::{Bounds, Interval, Span, validate_option_historicals};
use crate::models::{Historical, OptionChain, OptionInstrument, OptionMarketData, OptionOrder, OptionPosition};
use crate::urls::{
    aggregate_url, chains_url, marketdata_options_url, option_historicals_url,
    option_instruments_url, option_orders_url, option_positions_url,
};
use crate::util::{inputs_to_set, normalize_symbol};

#[derive(Deserialize)]
struct OptionHistoricalsResponse {
    #[serde(default)]
    data_points: Vec<Historical>,
}

/// Merges fetched market-data fields into an instrument's `extra` map, matching
/// the upstream `item.update(marketData[0])` behaviour.
fn merge_market_data(inst: &mut OptionInstrument, md: OptionMarketData) {
    if let Ok(Value::Object(map)) = serde_json::to_value(md) {
        for (k, v) in map {
            inst.extra.insert(k, v);
        }
    }
}

impl Client {
    /// All option orders collapsed by stock (aggregate positions).
    pub async fn get_aggregate_positions(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionPosition>> {
        require_login!(self);
        self.get_paginated(&aggregate_url(account_number), &[]).await
    }

    /// Open aggregate option positions.
    pub async fn get_aggregate_open_positions(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionPosition>> {
        require_login!(self);
        self.get_paginated(&aggregate_url(account_number), &[("nonzero", "True")])
            .await
    }

    /// All option orders ("market options").
    pub async fn get_market_options(&self) -> Result<Vec<OptionOrder>> {
        require_login!(self);
        self.get_paginated(&option_orders_url(None, None, None), &[]).await
    }

    /// All option positions ever held.
    pub async fn get_all_option_positions(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionPosition>> {
        require_login!(self);
        self.get_paginated(&option_positions_url(account_number), &[]).await
    }

    /// Open option positions.
    pub async fn get_open_option_positions(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionPosition>> {
        require_login!(self);
        self.get_paginated(&option_positions_url(account_number), &[("nonzero", "True")])
            .await
    }

    /// The options chain for a stock.
    pub async fn get_chains(&self, symbol: &str) -> Result<OptionChain> {
        let chain_id = self.id_for_chain(symbol).await?;
        self.get_regular(&chains_url(&chain_id), &[]).await
    }

    /// All tradable options for a stock, optionally filtered.
    pub async fn find_tradable_options(
        &self,
        symbol: &str,
        expiration_date: Option<&str>,
        strike_price: Option<&str>,
        option_type: Option<&str>,
    ) -> Result<Vec<OptionInstrument>> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let chain_id = match self.id_for_chain(&symbol).await {
            Ok(id) => id,
            Err(_) => {
                log::warn!("symbol {symbol} is not valid for finding options");
                return Ok(Vec::new());
            }
        };
        let mut payload: Vec<(&str, &str)> = vec![
            ("chain_id", chain_id.as_str()),
            ("chain_symbol", symbol.as_str()),
            ("state", "active"),
        ];
        if let Some(exp) = expiration_date {
            payload.push(("expiration_dates", exp));
        }
        if let Some(strike) = strike_price {
            payload.push(("strike_price", strike));
        }
        if let Some(t) = option_type {
            payload.push(("type", t));
        }
        self.get_paginated(&option_instruments_url(None), &payload).await
    }

    /// Options for one or more stocks at a given expiration, enriched with market data.
    pub async fn find_options_by_expiration(
        &self,
        symbols: &[&str],
        expiration_date: &str,
        option_type: Option<&str>,
    ) -> Result<Vec<OptionInstrument>> {
        require_login!(self);
        let symbols = inputs_to_set(symbols);
        let mut data = Vec::new();
        for symbol in &symbols {
            let options = self
                .find_tradable_options(symbol, Some(expiration_date), None, option_type)
                .await?;
            for mut item in options {
                if item.expiration_date.as_deref() != Some(expiration_date) {
                    continue;
                }
                self.enrich_option(&mut item).await;
                data.push(item);
            }
        }
        Ok(data)
    }

    /// Options for one or more stocks at a given strike, enriched with market data.
    pub async fn find_options_by_strike(
        &self,
        symbols: &[&str],
        strike_price: &str,
        option_type: Option<&str>,
    ) -> Result<Vec<OptionInstrument>> {
        require_login!(self);
        let symbols = inputs_to_set(symbols);
        let mut data = Vec::new();
        for symbol in &symbols {
            let options = self
                .find_tradable_options(symbol, None, Some(strike_price), option_type)
                .await?;
            for mut item in options {
                self.enrich_option(&mut item).await;
                data.push(item);
            }
        }
        Ok(data)
    }

    /// Options at a given expiration AND strike, enriched with market data.
    pub async fn find_options_by_expiration_and_strike(
        &self,
        symbols: &[&str],
        expiration_date: &str,
        strike_price: &str,
        option_type: Option<&str>,
    ) -> Result<Vec<OptionInstrument>> {
        require_login!(self);
        let symbols = inputs_to_set(symbols);
        let mut data = Vec::new();
        for symbol in &symbols {
            let options = self
                .find_tradable_options(symbol, Some(expiration_date), Some(strike_price), option_type)
                .await?;
            for mut item in options {
                if item.expiration_date.as_deref() != Some(expiration_date) {
                    continue;
                }
                self.enrich_option(&mut item).await;
                data.push(item);
            }
        }
        Ok(data)
    }

    /// Options whose `chance_of_profit_*` falls within `[profit_floor, profit_ceiling]`.
    ///
    /// `type_profit` is `"chance_of_profit_short"` or `"chance_of_profit_long"`.
    #[allow(clippy::too_many_arguments)]
    pub async fn find_options_by_specific_profitability(
        &self,
        symbols: &[&str],
        expiration_date: Option<&str>,
        strike_price: Option<&str>,
        option_type: Option<&str>,
        type_profit: &str,
        profit_floor: f64,
        profit_ceiling: f64,
    ) -> Result<Vec<OptionInstrument>> {
        require_login!(self);
        let type_profit = if type_profit == "chance_of_profit_short"
            || type_profit == "chance_of_profit_long"
        {
            type_profit
        } else {
            log::warn!("invalid type_profit; defaulting to chance_of_profit_short");
            "chance_of_profit_short"
        };
        let symbols = inputs_to_set(symbols);
        let mut data = Vec::new();
        for symbol in &symbols {
            let options = self
                .find_tradable_options(symbol, expiration_date, strike_price, option_type)
                .await?;
            for mut item in options {
                if let Some(exp) = expiration_date
                    && item.expiration_date.as_deref() != Some(exp) {
                        continue;
                    }
                self.enrich_option(&mut item).await;
                if let Some(value) = item
                    .extra
                    .get(type_profit)
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<f64>().ok())
                    && value >= profit_floor && value <= profit_ceiling {
                        data.push(item);
                    }
            }
        }
        Ok(data)
    }

    /// Market data (greeks, open interest, mark price, ...) for an option id.
    /// Returns an empty vec if the instrument can't be resolved.
    pub async fn get_option_market_data_by_id(&self, id: &str) -> Result<Vec<OptionMarketData>> {
        require_login!(self);
        let instrument = self.get_option_instrument_data_by_id(id).await?;
        let Some(inst_url) = instrument.url else {
            return Ok(Vec::new());
        };
        self.get_results(&marketdata_options_url(), &[("instruments", &inst_url)])
            .await
    }

    /// Market data for a specific option (by symbol/expiration/strike/type).
    pub async fn get_option_market_data(
        &self,
        symbols: &[&str],
        expiration_date: &str,
        strike_price: &str,
        option_type: &str,
    ) -> Result<Vec<Vec<OptionMarketData>>> {
        require_login!(self);
        let symbols = inputs_to_set(symbols);
        let option_type = option_type.trim().to_lowercase();
        let mut data = Vec::new();
        for symbol in &symbols {
            let option_id = self
                .id_for_option(symbol, expiration_date, strike_price, &option_type)
                .await?;
            data.push(self.get_option_market_data_by_id(&option_id).await?);
        }
        Ok(data)
    }

    /// Instrument data for an option id.
    pub async fn get_option_instrument_data_by_id(&self, id: &str) -> Result<OptionInstrument> {
        self.get_regular(&option_instruments_url(Some(id)), &[]).await
    }

    /// Instrument data for a specific option (by symbol/expiration/strike/type).
    pub async fn get_option_instrument_data(
        &self,
        symbol: &str,
        expiration_date: &str,
        strike_price: &str,
        option_type: &str,
    ) -> Result<OptionInstrument> {
        let symbol = normalize_symbol(symbol);
        let option_type = option_type.trim().to_lowercase();
        let option_id = self
            .id_for_option(&symbol, expiration_date, strike_price, &option_type)
            .await?;
        self.get_regular(&option_instruments_url(Some(&option_id)), &[]).await
    }

    /// Historical price buckets for a specific option.
    ///
    /// Defaults upstream: `interval = "hour"`, `span = "week"`, `bounds = "regular"`.
    /// Allowed spans: `day`, `week`, `year`, `5year`.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_option_historicals(
        &self,
        symbol: &str,
        expiration_date: &str,
        strike_price: &str,
        option_type: &str,
        interval: Interval,
        span: Span,
        bounds: Bounds,
    ) -> Result<Vec<Historical>> {
        let symbol = normalize_symbol(symbol);
        let option_type = option_type.trim().to_lowercase();
        validate_option_historicals(interval, span, bounds)?;
        let option_id = self
            .id_for_option(&symbol, expiration_date, strike_price, &option_type)
            .await?;
        let resp: OptionHistoricalsResponse = self
            .get_regular(
                &option_historicals_url(&option_id),
                &[
                    ("span", span.as_str()),
                    ("interval", interval.as_str()),
                    ("bounds", bounds.as_str()),
                ],
            )
            .await?;
        let mut out = Vec::with_capacity(resp.data_points.len());
        for mut point in resp.data_points {
            point.symbol = Some(symbol.clone());
            out.push(point);
        }
        Ok(out)
    }

    /// Fetches market data for an option instrument and merges it into `extra`.
    /// Errors are ignored (the option is left un-enriched), mirroring upstream.
    async fn enrich_option(&self, item: &mut OptionInstrument) {
        if let Ok(market_data) = self.get_option_market_data_by_id(&item.id).await
            && let Some(md) = market_data.into_iter().next() {
                merge_market_data(item, md);
            }
    }
}
