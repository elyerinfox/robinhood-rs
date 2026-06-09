//! `orders.py` — placing, cancelling, and querying stock / option / crypto orders.

use serde_json::{Value, json};
use uuid::Uuid;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{CryptoOrder, OptionOrder, SpreadLeg, StockOrder, TaxLotSpec};
use crate::urls::{
    cancel_url, crypto_cancel_url, crypto_orders_url, option_cancel_url, option_instruments_url,
    option_orders_url, order_crypto_url, orders_url,
};
use crate::util::{normalize_symbol, round_price};

/// Formats an `f64` using its shortest round-trip representation.
fn num(value: f64) -> String {
    format!("{value}")
}

/// Python's `requests` form-encodes booleans as `"True"`/`"False"`; the stock
/// order endpoint is a form POST, so mirror that exactly.
fn pybool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// Rejects a fractional quantity for order types that require whole shares.
///
/// Robinhood only allows fractional shares to be traded with `market` orders
/// (good-for-day); limit / stop / stop-limit / trailing-stop orders require a
/// whole-share quantity, and it otherwise rejects them with
/// `"Invalid time in force for fractional order"`. Catch it locally with a
/// clearer message before the round-trip.
fn require_whole_shares(quantity: f64) -> Result<()> {
    if quantity.fract() != 0.0 {
        return Err(Error::invalid(format!(
            "this order type requires a whole-share quantity ({quantity} is fractional); \
             fractional shares can only be traded with market orders"
        )));
    }
    Ok(())
}

impl Client {
    // ------------------------------ queries ----------------------------------

    /// All stock orders ever placed.
    pub async fn get_all_stock_orders(
        &self,
        account_number: Option<&str>,
        start_date: Option<&str>,
    ) -> Result<Vec<StockOrder>> {
        require_login!(self);
        self.get_paginated(&orders_url(None, account_number, start_date), &[]).await
    }

    /// All option orders ever placed.
    pub async fn get_all_option_orders(
        &self,
        account_number: Option<&str>,
        start_date: Option<&str>,
    ) -> Result<Vec<OptionOrder>> {
        require_login!(self);
        self.get_paginated(&option_orders_url(None, account_number, start_date), &[])
            .await
    }

    /// All crypto orders ever placed.
    pub async fn get_all_crypto_orders(&self) -> Result<Vec<CryptoOrder>> {
        require_login!(self);
        self.get_paginated(&crypto_orders_url(None), &[]).await
    }

    /// Currently open stock orders.
    pub async fn get_all_open_stock_orders(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<StockOrder>> {
        require_login!(self);
        let orders = self.get_paginated::<StockOrder>(&orders_url(None, account_number, None), &[]).await?;
        Ok(orders.into_iter().filter(|o| o.cancel.is_some()).collect())
    }

    /// Currently open option orders.
    pub async fn get_all_open_option_orders(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionOrder>> {
        require_login!(self);
        let orders = self
            .get_paginated::<OptionOrder>(&option_orders_url(None, account_number, None), &[])
            .await?;
        Ok(orders.into_iter().filter(|o| o.cancel_url.is_some()).collect())
    }

    /// Currently open crypto orders.
    pub async fn get_all_open_crypto_orders(&self) -> Result<Vec<CryptoOrder>> {
        require_login!(self);
        let orders = self.get_paginated::<CryptoOrder>(&crypto_orders_url(None), &[]).await?;
        Ok(orders.into_iter().filter(|o| o.cancel_url.is_some()).collect())
    }

    /// Info for a single stock order.
    pub async fn get_stock_order_info(&self, order_id: &str) -> Result<StockOrder> {
        require_login!(self);
        self.get_regular(&orders_url(Some(order_id), None, None), &[]).await
    }

    /// Info for a single option order.
    pub async fn get_option_order_info(&self, order_id: &str) -> Result<OptionOrder> {
        require_login!(self);
        self.get_regular(&option_orders_url(Some(order_id), None, None), &[])
            .await
    }

    /// Info for a single crypto order.
    pub async fn get_crypto_order_info(&self, order_id: &str) -> Result<CryptoOrder> {
        require_login!(self);
        self.get_regular(&crypto_orders_url(Some(order_id)), &[]).await
    }

    /// Returns stock orders matching all `(key, value)` filters (string equality).
    /// A `"symbol"` filter is resolved to the matching instrument url.
    pub async fn find_stock_orders(&self, filters: &[(&str, &str)]) -> Result<Vec<StockOrder>> {
        require_login!(self);
        let orders = self.get_all_stock_orders(None, None).await?;
        if filters.is_empty() {
            return Ok(orders);
        }
        let mut resolved: Vec<(String, String)> = Vec::new();
        for (key, value) in filters {
            if *key == "symbol" {
                match self
                    .get_instruments_by_symbols(&[value])
                    .await?
                    .into_iter()
                    .next()
                    .and_then(|i| i.url)
                {
                    Some(url) => resolved.push(("instrument".to_string(), url)),
                    None => return Ok(Vec::new()),
                }
            } else {
                resolved.push((key.to_string(), value.to_string()));
            }
        }
        let mut out = Vec::new();
        for order in orders {
            let value = serde_json::to_value(&order)?;
            let matches = resolved.iter().all(|(k, v)| match value.get(k) {
                Some(Value::String(s)) => s == v,
                Some(other) => other.to_string().trim_matches('"') == v.as_str(),
                None => false,
            });
            if matches {
                out.push(order);
            }
        }
        Ok(out)
    }

    // ------------------------------ cancels ----------------------------------

    /// Cancels a single stock order.
    pub async fn cancel_stock_order(&self, order_id: &str) -> Result<Value> {
        require_login!(self);
        self.post_empty_value(&cancel_url(order_id)).await
    }

    /// Cancels a single option order.
    pub async fn cancel_option_order(&self, order_id: &str) -> Result<Value> {
        require_login!(self);
        self.post_empty_value(&option_cancel_url(order_id)).await
    }

    /// Cancels a single crypto order.
    pub async fn cancel_crypto_order(&self, order_id: &str) -> Result<Value> {
        require_login!(self);
        self.post_empty_value(&crypto_cancel_url(order_id)).await
    }

    /// Cancels every open stock order; returns the orders that were cancelled.
    pub async fn cancel_all_stock_orders(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<StockOrder>> {
        require_login!(self);
        let open = self.get_all_open_stock_orders(account_number).await?;
        for order in &open {
            if let Some(url) = &order.cancel {
                let _ = self.post_empty_value(url).await;
            }
        }
        Ok(open)
    }

    /// Cancels every open option order; returns the orders that were cancelled.
    pub async fn cancel_all_option_orders(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<OptionOrder>> {
        require_login!(self);
        let open = self.get_all_open_option_orders(account_number).await?;
        for order in &open {
            if let Some(url) = &order.cancel_url {
                let _ = self.post_empty_value(url).await;
            }
        }
        Ok(open)
    }

    /// Cancels every open crypto order; returns the orders that were cancelled.
    pub async fn cancel_all_crypto_orders(&self) -> Result<Vec<CryptoOrder>> {
        require_login!(self);
        let open = self.get_all_open_crypto_orders().await?;
        for order in &open {
            if let Some(url) = &order.cancel_url {
                let _ = self.post_empty_value(url).await;
            }
        }
        Ok(open)
    }

    // ------------------------------- modify ----------------------------------

    /// Modifies an open stock order by cancelling it and placing a replacement.
    ///
    /// Only the supplied overrides change; the symbol, side, time-in-force,
    /// extended-hours flag, and order shape (limit/stop) are carried over from
    /// the existing order. Pass `None` to leave a value unchanged.
    ///
    /// This is **cancel-and-replace**, not an atomic edit, so there is a brief
    /// window with no active order. The replacement uses the order's original
    /// quantity unless `new_quantity` is given (relevant for partially-filled
    /// orders). Errors (leaving the original untouched) if the order is no
    /// longer open.
    pub async fn modify_stock_order(
        &self,
        order_id: &str,
        new_stop_price: Option<f64>,
        new_limit_price: Option<f64>,
        new_quantity: Option<f64>,
    ) -> Result<StockOrder> {
        require_login!(self);
        let order = self.get_stock_order_info(order_id).await?;
        if order.cancel.is_none() {
            return Err(Error::invalid(
                "order is not open (already filled or cancelled) and cannot be modified",
            ));
        }

        let side = order
            .side
            .clone()
            .ok_or_else(|| Error::not_found("order has no side"))?;
        let symbol = match order.symbol.clone() {
            Some(s) if !s.is_empty() => s,
            _ => {
                let url = order
                    .instrument
                    .clone()
                    .ok_or_else(|| Error::not_found("order has no instrument url"))?;
                self.get_symbol_by_url(&url).await?
            }
        };
        let quantity = match new_quantity {
            Some(q) => q,
            None => order
                .quantity
                .as_deref()
                .and_then(|q| q.parse::<f64>().ok())
                .ok_or_else(|| Error::not_found("order has no quantity"))?,
        };
        let existing_limit = if order.kind.as_deref() == Some("limit") {
            order.price.as_deref().and_then(|p| p.parse::<f64>().ok())
        } else {
            None
        };
        let existing_stop = order
            .stop_price
            .as_deref()
            .and_then(|p| p.parse::<f64>().ok());
        let limit_price = new_limit_price.or(existing_limit);
        let stop_price = new_stop_price.or(existing_stop);
        let time_in_force = order.time_in_force.clone().unwrap_or_else(|| "gtc".to_string());
        let extended_hours = order.extended_hours.unwrap_or(false);

        // Cancel first; if this fails the original order is left untouched.
        self.cancel_stock_order(order_id).await?;
        self.order(
            &symbol,
            quantity,
            &side,
            limit_price,
            stop_price,
            None,
            &time_in_force,
            extended_hours,
            "regular_hours",
        )
        .await
    }

    /// Convenience: changes the stop price of an open stop-loss / stop-limit
    /// order (cancel-and-replace). See [`Client::modify_stock_order`].
    pub async fn modify_stop_loss(&self, order_id: &str, new_stop_price: f64) -> Result<StockOrder> {
        self.modify_stock_order(order_id, Some(new_stop_price), None, None).await
    }

    // --------------------------- stock orders --------------------------------

    /// The generic stock order primitive used by all the `order_*` helpers.
    ///
    /// Defaults that mirror upstream: `time_in_force = "gtc"`,
    /// `market_hours = "regular_hours"`.
    #[allow(clippy::too_many_arguments)]
    pub async fn order(
        &self,
        symbol: &str,
        quantity: f64,
        side: &str,
        limit_price: Option<f64>,
        stop_price: Option<f64>,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
        market_hours: &str,
    ) -> Result<StockOrder> {
        require_login!(self);
        // A limit/stop order (anything but a plain market order) can't be fractional.
        if limit_price.is_some() || stop_price.is_some() {
            require_whole_shares(quantity)?;
        }
        let symbol = normalize_symbol(symbol);
        let price_type = if side == "buy" { "ask_price" } else { "bid_price" };

        let mut order_type = "market";
        let mut trigger = "immediate";
        let price: Option<f64>;
        let mut stop: Option<f64> = None;

        match (limit_price, stop_price) {
            (Some(l), Some(s)) => {
                price = Some(round_price(l));
                stop = Some(round_price(s));
                order_type = "limit";
                trigger = "stop";
            }
            (Some(l), None) => {
                price = Some(round_price(l));
                order_type = "limit";
            }
            (None, Some(s)) => {
                let s = round_price(s);
                stop = Some(s);
                price = if side == "buy" { Some(s) } else { None };
                trigger = "stop";
            }
            (None, None) => {
                price = Some(self.latest_price_rounded(&symbol, Some(price_type), extended_hours).await?);
            }
        }

        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let instrument_url = self
            .get_instruments_by_symbols(&[&symbol])
            .await?
            .into_iter()
            .next()
            .and_then(|i| i.url)
            .ok_or_else(|| Error::not_found(format!("no instrument url for {symbol}")))?;
        let ask = self.latest_price_rounded(&symbol, Some("ask_price"), extended_hours).await?;
        let bid = self.latest_price_rounded(&symbol, Some("bid_price"), extended_hours).await?;
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.6f").to_string();

        // Market-hours adjustments (see upstream `order`).
        let mut final_type = order_type.to_string();
        let mut include_price = price.is_some();
        let mut preset: Option<&str> = None;
        let mut quantity_str = num(quantity);
        if market_hours == "regular_hours" {
            if side == "buy" {
                if trigger == "stop" {
                    // A buy stop can't carry the preset-collar (it conflicts with
                    // the stop pricing -> "Invalid limit order"). A stop-limit
                    // keeps its explicit limit; a stop-loss is a stop-market
                    // (no price). The preset only applies to immediate buys.
                    if order_type != "limit" {
                        include_price = false;
                    }
                } else {
                    preset = Some("0.05");
                    final_type = "limit".to_string();
                }
            } else if order_type == "market" && side == "sell" {
                include_price = false;
            }
        } else if market_hours == "extended_hours" || market_hours == "all_day_hours" {
            final_type = "limit".to_string();
            quantity_str = (quantity as i64).to_string();
        }

        let mut form: Vec<(&str, String)> = Vec::new();
        form.push(("account", account_url));
        form.push(("instrument", instrument_url));
        form.push(("symbol", symbol.clone()));
        if include_price
            && let Some(p) = price {
                form.push(("price", num(p)));
            }
        form.push(("ask_price", num(ask)));
        form.push(("bid_ask_timestamp", timestamp));
        form.push(("bid_price", num(bid)));
        form.push(("quantity", quantity_str));
        form.push(("ref_id", Uuid::new_v4().to_string()));
        form.push(("type", final_type));
        if let Some(s) = stop {
            form.push(("stop_price", num(s)));
        }
        form.push(("time_in_force", time_in_force.to_string()));
        form.push(("trigger", trigger.to_string()));
        form.push(("side", side.to_string()));
        form.push(("market_hours", market_hours.to_string()));
        form.push(("extended_hours", pybool(extended_hours).to_string()));
        form.push(("order_form_version", "4".to_string()));
        if let Some(p) = preset {
            form.push(("preset_percent_limit", p.to_string()));
        }

        self.post_form(&orders_url(None, account_number, None), &form).await
    }

    /// Market buy.
    pub async fn order_buy_market(
        &self,
        symbol: &str,
        quantity: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "buy", None, None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Market buy of a fractional quantity (defaults `time_in_force = "gfd"`).
    pub async fn order_buy_fractional_by_quantity(
        &self,
        symbol: &str,
        quantity: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "buy", None, None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Market buy of a dollar amount of fractional shares.
    pub async fn order_buy_fractional_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
        market_hours: &str,
    ) -> Result<StockOrder> {
        if amount_in_dollars < 1.0 {
            return Err(Error::invalid("fractional share price must be at least 1.00"));
        }
        let price = self.latest_price_rounded(symbol, Some("ask_price"), extended_hours).await?;
        let shares = if price == 0.0 { 0.0 } else { round_price(amount_in_dollars / price) };
        self.order(symbol, shares, "buy", None, None, account_number, time_in_force, extended_hours, market_hours)
            .await
    }

    /// Limit buy.
    pub async fn order_buy_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "buy", Some(limit_price), None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Stop-loss buy (becomes a market order at `stop_price`).
    pub async fn order_buy_stop_loss(
        &self,
        symbol: &str,
        quantity: f64,
        stop_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "buy", None, Some(stop_price), account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Stop-limit buy.
    #[allow(clippy::too_many_arguments)]
    pub async fn order_buy_stop_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        stop_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "buy", Some(limit_price), Some(stop_price), account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Trailing-stop buy. `trail_type` is `"percentage"` or `"amount"`.
    pub async fn order_buy_trailing_stop(
        &self,
        symbol: &str,
        quantity: f64,
        trail_amount: f64,
        trail_type: &str,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order_trailing_stop(symbol, quantity, "buy", trail_amount, trail_type, None, time_in_force, extended_hours)
            .await
    }

    /// Market sell.
    pub async fn order_sell_market(
        &self,
        symbol: &str,
        quantity: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "sell", None, None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Market sell of a fractional quantity.
    pub async fn order_sell_fractional_by_quantity(
        &self,
        symbol: &str,
        quantity: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
        market_hours: &str,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "sell", None, None, account_number, time_in_force, extended_hours, market_hours)
            .await
    }

    /// Market sell of a dollar amount of fractional shares.
    pub async fn order_sell_fractional_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        if amount_in_dollars < 1.0 {
            return Err(Error::invalid("fractional share price must be at least 1.00"));
        }
        let price = self.latest_price_rounded(symbol, Some("bid_price"), extended_hours).await?;
        let shares = if price == 0.0 { 0.0 } else { round_price(amount_in_dollars / price) };
        self.order(symbol, shares, "sell", None, None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Limit sell.
    pub async fn order_sell_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "sell", Some(limit_price), None, account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Stop-loss sell.
    pub async fn order_sell_stop_loss(
        &self,
        symbol: &str,
        quantity: f64,
        stop_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "sell", None, Some(stop_price), account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Stop-limit sell.
    #[allow(clippy::too_many_arguments)]
    pub async fn order_sell_stop_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        stop_price: f64,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order(symbol, quantity, "sell", Some(limit_price), Some(stop_price), account_number, time_in_force, extended_hours, "regular_hours")
            .await
    }

    /// Trailing-stop sell. `trail_type` is `"percentage"` or `"amount"`.
    pub async fn order_sell_trailing_stop(
        &self,
        symbol: &str,
        quantity: f64,
        trail_amount: f64,
        trail_type: &str,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        self.order_trailing_stop(symbol, quantity, "sell", trail_amount, trail_type, None, time_in_force, extended_hours)
            .await
    }

    /// The generic trailing-stop primitive (JSON order with a `trailing_peg`).
    #[allow(clippy::too_many_arguments)]
    pub async fn order_trailing_stop(
        &self,
        symbol: &str,
        quantity: f64,
        side: &str,
        trail_amount: f64,
        trail_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
    ) -> Result<StockOrder> {
        require_login!(self);
        require_whole_shares(quantity)?;
        let symbol = normalize_symbol(symbol);
        let stock_price = self.latest_price_rounded(&symbol, None, extended_hours).await?;
        let (margin, percentage) = if trail_type == "amount" {
            (trail_amount, 0.0)
        } else {
            (stock_price * trail_amount * 0.01, trail_amount)
        };
        let stop_price = round_price(if side == "buy" {
            stock_price + margin
        } else {
            stock_price - margin
        });

        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let instrument_url = self
            .get_instruments_by_symbols(&[&symbol])
            .await?
            .into_iter()
            .next()
            .and_then(|i| i.url)
            .ok_or_else(|| Error::not_found(format!("no instrument url for {symbol}")))?;

        let mut payload = json!({
            "account": account_url,
            "instrument": instrument_url,
            "symbol": symbol,
            "quantity": quantity,
            "ref_id": Uuid::new_v4().to_string(),
            "type": "market",
            "stop_price": stop_price,
            "time_in_force": time_in_force,
            "trigger": "stop",
            "side": side,
            "extended_hours": extended_hours,
        });
        if side == "buy" {
            payload["price"] = json!(round_price(stop_price * 1.05));
        }
        if trail_type == "amount" {
            payload["trailing_peg"] =
                json!({"type": "price", "price": {"amount": trail_amount, "currency_code": "USD"}});
        } else {
            payload["trailing_peg"] = json!({"type": "percentage", "percentage": num(percentage)});
        }

        self.post_json(&orders_url(None, account_number, None), &payload).await
    }

    // --------------------------- option orders -------------------------------

    /// Limit order for an option credit spread.
    pub async fn order_option_credit_spread(
        &self,
        price: f64,
        symbol: &str,
        quantity: f64,
        spread: &[SpreadLeg],
        time_in_force: &str,
        account_number: Option<&str>,
    ) -> Result<OptionOrder> {
        self.order_option_spread("credit", price, symbol, quantity, spread, account_number, time_in_force)
            .await
    }

    /// Limit order for an option debit spread.
    pub async fn order_option_debit_spread(
        &self,
        price: f64,
        symbol: &str,
        quantity: f64,
        spread: &[SpreadLeg],
        time_in_force: &str,
        account_number: Option<&str>,
    ) -> Result<OptionOrder> {
        self.order_option_spread("debit", price, symbol, quantity, spread, account_number, time_in_force)
            .await
    }

    /// Generic limit order for a (possibly multi-leg) option spread.
    #[allow(clippy::too_many_arguments)]
    pub async fn order_option_spread(
        &self,
        direction: &str,
        price: f64,
        symbol: &str,
        quantity: f64,
        spread: &[SpreadLeg],
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let mut legs = Vec::with_capacity(spread.len());
        for leg in spread {
            let option_id = self
                .id_for_option(&symbol, &leg.expiration_date, &leg.strike, &leg.option_type)
                .await?;
            legs.push(json!({
                "position_effect": leg.effect,
                "side": leg.action,
                "ratio_quantity": leg.ratio_quantity,
                "option": option_instruments_url(Some(&option_id)),
            }));
        }
        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let payload = json!({
            "account": account_url,
            "direction": direction,
            "time_in_force": time_in_force,
            "legs": legs,
            "type": "limit",
            "trigger": "immediate",
            "price": price,
            "quantity": quantity,
            "override_day_trade_checks": false,
            "override_dtbp_checks": false,
            "ref_id": Uuid::new_v4().to_string(),
        });
        self.post_json(&option_orders_url(None, account_number, None), &payload).await
    }

    /// Limit order to buy a single option (long call/put).
    #[allow(clippy::too_many_arguments)]
    pub async fn order_buy_option_limit(
        &self,
        position_effect: &str,
        credit_or_debit: &str,
        price: f64,
        symbol: &str,
        quantity: f64,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        self.single_leg_option_order("buy", position_effect, credit_or_debit, price, None, "immediate", symbol, quantity, expiration_date, strike, option_type, account_number, time_in_force)
            .await
    }

    /// Stop-limit order to buy a single option.
    #[allow(clippy::too_many_arguments)]
    pub async fn order_buy_option_stop_limit(
        &self,
        position_effect: &str,
        credit_or_debit: &str,
        limit_price: f64,
        stop_price: f64,
        symbol: &str,
        quantity: f64,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        self.single_leg_option_order("buy", position_effect, credit_or_debit, limit_price, Some(stop_price), "stop", symbol, quantity, expiration_date, strike, option_type, account_number, time_in_force)
            .await
    }

    /// Limit order to sell a single option (short call/put).
    #[allow(clippy::too_many_arguments)]
    pub async fn order_sell_option_limit(
        &self,
        position_effect: &str,
        credit_or_debit: &str,
        price: f64,
        symbol: &str,
        quantity: f64,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        self.single_leg_option_order("sell", position_effect, credit_or_debit, price, None, "immediate", symbol, quantity, expiration_date, strike, option_type, account_number, time_in_force)
            .await
    }

    /// Stop-limit order to sell a single option.
    #[allow(clippy::too_many_arguments)]
    pub async fn order_sell_option_stop_limit(
        &self,
        position_effect: &str,
        credit_or_debit: &str,
        limit_price: f64,
        stop_price: f64,
        symbol: &str,
        quantity: f64,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        self.single_leg_option_order("sell", position_effect, credit_or_debit, limit_price, Some(stop_price), "stop", symbol, quantity, expiration_date, strike, option_type, account_number, time_in_force)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn single_leg_option_order(
        &self,
        side: &str,
        position_effect: &str,
        credit_or_debit: &str,
        price: f64,
        stop_price: Option<f64>,
        trigger: &str,
        symbol: &str,
        quantity: f64,
        expiration_date: &str,
        strike: &str,
        option_type: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let option_id = self
            .id_for_option(&symbol, expiration_date, strike, option_type)
            .await?;
        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let mut payload = json!({
            "account": account_url,
            "direction": credit_or_debit,
            "time_in_force": time_in_force,
            "legs": [{
                "position_effect": position_effect,
                "side": side,
                "ratio_quantity": 1,
                "option": option_instruments_url(Some(&option_id)),
            }],
            "type": "limit",
            "trigger": trigger,
            "price": price,
            "quantity": quantity,
            "override_day_trade_checks": false,
            "override_dtbp_checks": false,
            "ref_id": Uuid::new_v4().to_string(),
        });
        if let Some(sp) = stop_price {
            payload["stop_price"] = json!(sp);
        }
        self.post_json(&option_orders_url(None, account_number, None), &payload).await
    }

    /// Limit sell of a single option by its instrument id (skips symbol/strike resolution).
    #[allow(clippy::too_many_arguments)]
    pub async fn order_sell_option_limit_by_id(
        &self,
        position_effect: &str,
        credit_or_debit: &str,
        price: f64,
        quantity: f64,
        option_id: &str,
        account_number: Option<&str>,
        time_in_force: &str,
    ) -> Result<OptionOrder> {
        require_login!(self);
        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let payload = json!({
            "account": account_url,
            "direction": credit_or_debit,
            "time_in_force": time_in_force,
            "legs": [{
                "position_effect": position_effect,
                "side": "sell",
                "ratio_quantity": 1,
                "option": option_instruments_url(Some(option_id)),
            }],
            "type": "limit",
            "trigger": "immediate",
            "price": price,
            "quantity": quantity,
            "override_day_trade_checks": false,
            "override_dtbp_checks": false,
            "ref_id": Uuid::new_v4().to_string(),
        });
        self.post_json(&option_orders_url(None, account_number, None), &payload).await
    }

    /// Market sell that closes specific open tax lots ("Sell by Lot"). The total
    /// quantity sold is the sum of the lot quantities.
    pub async fn order_sell_tax_lot(
        &self,
        symbol: &str,
        lots: &[TaxLotSpec],
        account_number: Option<&str>,
        time_in_force: &str,
        extended_hours: bool,
        market_hours: &str,
    ) -> Result<StockOrder> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        if lots.is_empty() {
            return Err(Error::invalid("lots list cannot be empty"));
        }
        let market_hours = if extended_hours && market_hours == "regular_hours" {
            "extended_hours"
        } else {
            market_hours
        };

        let mut total = 0f64;
        let mut tax_lots = Vec::with_capacity(lots.len());
        for lot in lots {
            let qty: f64 = lot
                .quantity
                .parse()
                .map_err(|_| Error::invalid(format!("invalid lot quantity: {}", lot.quantity)))?;
            total += qty;
            tax_lots.push(json!({"open_lot_id": lot.open_lot_id, "quantity": lot.quantity}));
        }

        let account_url = self
            .load_account_profile(account_number)
            .await?
            .url
            .ok_or_else(|| Error::not_found("account profile has no url"))?;
        let instrument_url = self
            .get_instruments_by_symbols(&[&symbol])
            .await?
            .into_iter()
            .next()
            .and_then(|i| i.url)
            .ok_or_else(|| Error::not_found(format!("no instrument url for {symbol}")))?;
        let ask = self.latest_price_rounded(&symbol, Some("ask_price"), extended_hours).await?;
        let bid = self.latest_price_rounded(&symbol, Some("bid_price"), extended_hours).await?;
        let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

        let payload = json!({
            "account": account_url,
            "instrument": instrument_url,
            "symbol": symbol,
            "ask_price": ask,
            "bid_ask_timestamp": timestamp,
            "bid_price": bid,
            "estimated_fees": [],
            "estimated_total_fee": "0.00",
            "quantity": num(total),
            "tax_lot_selection_type": "custom",
            "tax_lots": tax_lots,
            "market_hours": market_hours,
            "order_form_version": 7,
            "position_effect": "close",
            "ref_id": Uuid::new_v4().to_string(),
            "side": "sell",
            "time_in_force": time_in_force,
            "trigger": "immediate",
            "type": "market",
            "extended_hours": extended_hours,
        });
        self.post_json(&orders_url(None, account_number, None), &payload).await
    }

    // --------------------------- crypto orders -------------------------------

    /// Market buy of crypto by dollar amount.
    pub async fn order_buy_crypto_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "buy", amount_in_dollars, "price", None, time_in_force).await
    }

    /// Market buy of crypto by quantity.
    pub async fn order_buy_crypto_by_quantity(
        &self,
        symbol: &str,
        quantity: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "buy", quantity, "quantity", None, time_in_force).await
    }

    /// Limit buy of crypto by quantity.
    pub async fn order_buy_crypto_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "buy", quantity, "quantity", Some(limit_price), time_in_force).await
    }

    /// Limit buy of crypto by dollar amount.
    pub async fn order_buy_crypto_limit_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        limit_price: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "buy", amount_in_dollars, "price", Some(limit_price), time_in_force).await
    }

    /// Market sell of crypto by dollar amount.
    pub async fn order_sell_crypto_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "sell", amount_in_dollars, "price", None, time_in_force).await
    }

    /// Market sell of crypto by quantity.
    pub async fn order_sell_crypto_by_quantity(
        &self,
        symbol: &str,
        quantity: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "sell", quantity, "quantity", None, time_in_force).await
    }

    /// Limit sell of crypto by quantity.
    pub async fn order_sell_crypto_limit(
        &self,
        symbol: &str,
        quantity: f64,
        limit_price: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "sell", quantity, "quantity", Some(limit_price), time_in_force).await
    }

    /// Limit sell of crypto by dollar amount.
    pub async fn order_sell_crypto_limit_by_price(
        &self,
        symbol: &str,
        amount_in_dollars: f64,
        limit_price: f64,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        self.order_crypto(symbol, "sell", amount_in_dollars, "price", Some(limit_price), time_in_force).await
    }

    /// The generic crypto order primitive.
    ///
    /// `amount_in` is `"quantity"` (trade an amount of crypto) or `"price"`
    /// (trade a dollar amount). Posts are retried up to 3 times; the `ref_id`
    /// guards against duplicate orders.
    pub async fn order_crypto(
        &self,
        symbol: &str,
        side: &str,
        quantity_or_price: f64,
        amount_in: &str,
        limit_price: Option<f64>,
        time_in_force: &str,
    ) -> Result<CryptoOrder> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let crypto_id = self.get_crypto_id(&symbol).await?;
        let price_type = if side == "buy" { "ask_price" } else { "bid_price" };

        let (order_type, price) = match limit_price {
            Some(l) => ("limit", l),
            None => {
                let quote = self.get_crypto_quote_from_id(&crypto_id).await?;
                let raw = if price_type == "ask_price" {
                    quote.ask_price
                } else {
                    quote.bid_price
                };
                ("market", round_price(raw.and_then(|s| s.parse().ok()).unwrap_or(0.0)))
            }
        };
        let quantity = if amount_in == "quantity" {
            quantity_or_price
        } else if price == 0.0 {
            0.0
        } else {
            round_price(quantity_or_price / price)
        };

        let account_id = self
            .load_crypto_profile()
            .await?
            .id
            .ok_or_else(|| Error::not_found("crypto profile has no id"))?;
        let payload = json!({
            "account_id": account_id,
            "currency_pair_id": crypto_id,
            "price": price,
            "quantity": quantity,
            "ref_id": Uuid::new_v4().to_string(),
            "side": side,
            "time_in_force": time_in_force,
            "type": order_type,
        });

        let url = order_crypto_url();
        let mut attempts = 3;
        loop {
            match self.post_json::<CryptoOrder, _>(&url, &payload).await {
                Ok(order) => return Ok(order),
                Err(e) => {
                    attempts -= 1;
                    if attempts == 0 {
                        return Err(e);
                    }
                }
            }
        }
    }

    /// Fetches the latest price for a symbol and rounds it (helper for orders).
    async fn latest_price_rounded(
        &self,
        symbol: &str,
        price_type: Option<&str>,
        extended_hours: bool,
    ) -> Result<f64> {
        let price = self
            .get_latest_price(&[symbol], price_type, extended_hours)
            .await?
            .into_iter()
            .next()
            .flatten();
        Ok(round_price(price.and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::require_whole_shares;

    #[test]
    fn whole_share_guard() {
        assert!(require_whole_shares(1.0).is_ok());
        assert!(require_whole_shares(10.0).is_ok());
        assert!(require_whole_shares(0.13).is_err());
        assert!(require_whole_shares(2.5).is_err());
    }
}
