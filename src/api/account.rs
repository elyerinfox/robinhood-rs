//! `account.py` — positions, dividends, transfers, documents, watchlists,
//! and the `build_holdings` / `build_user_profile` aggregates.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{
    BankAccount, ClosedTaxLot, Dividend, DividendSummary, Document, GenericRecord, Holding,
    Holdings, LatestNotification, PhoenixAccount, PortfolioHistoricals, Position, SelectedTaxLot,
    TaxLot, UserAccountSummary, Watchlist,
};
use crate::urls::{
    banktransfers_url, cardtransactions_url, daytrades_url, dividends_url, documents_url,
    interest_url, linked_url, margin_url, margininterest_url, notifications_url, phoenix_url,
    portfolios_historicals_url, positions_url, referral_url, stockloan_url, subscription_url,
    tax_lots_closed_url, tax_lots_open_url, tax_lots_selected_url, unifiedtransfers_url,
    watchlists_url, wiretransfers_url,
};
use crate::historicals::{Bounds, Interval, Span, validate_portfolio_historicals};
use crate::util::{inputs_to_set, normalize_symbol, round_price};

fn parse_f64(value: &Option<String>) -> f64 {
    value.as_deref().and_then(|s| s.parse().ok()).unwrap_or(0.0)
}

fn fmt2(value: f64) -> String {
    format!("{value:.2}")
}

impl Client {
    /// Unified account snapshot (`load_phoenix_account`).
    pub async fn load_phoenix_account(&self) -> Result<PhoenixAccount> {
        require_login!(self);
        self.get_regular(&phoenix_url(), &[]).await
    }

    /// Portfolio equity over time. `interval` may be `None` only with
    /// [`Span::All`](crate::Span::All).
    pub async fn get_historical_portfolio(
        &self,
        interval: Option<Interval>,
        span: Span,
        bounds: Bounds,
    ) -> Result<PortfolioHistoricals> {
        require_login!(self);
        validate_portfolio_historicals(interval, span, bounds)?;

        let account = self
            .load_account_profile(None)
            .await?
            .account_number
            .ok_or_else(|| Error::not_found("account profile has no account_number"))?;
        let url = portfolios_historicals_url(&account);
        let mut query: Vec<(&str, &str)> = Vec::new();
        if let Some(iv) = interval {
            query.push(("interval", iv.as_str()));
        }
        query.push(("span", span.as_str()));
        query.push(("bounds", bounds.as_str()));
        self.get_regular(&url, &query).await
    }

    /// Every position ever traded.
    pub async fn get_all_positions(&self) -> Result<Vec<Position>> {
        require_login!(self);
        self.get_paginated(&positions_url(None), &[]).await
    }

    /// Currently held stock positions.
    pub async fn get_open_stock_positions(
        &self,
        account_number: Option<&str>,
    ) -> Result<Vec<Position>> {
        require_login!(self);
        self.get_paginated(&positions_url(account_number), &[("nonzero", "true")])
            .await
    }

    /// Dividend transactions.
    pub async fn get_dividends(&self) -> Result<Vec<Dividend>> {
        require_login!(self);
        self.get_paginated(&dividends_url(), &[]).await
    }

    /// Total dollar amount of dividends paid (paid + reinvested).
    pub async fn get_total_dividends(&self) -> Result<f64> {
        require_login!(self);
        let dividends = self.get_dividends().await?;
        let total = dividends
            .iter()
            .filter(|d| matches!(d.state.as_deref(), Some("paid") | Some("reinvested")))
            .map(|d| parse_f64(&d.amount))
            .sum();
        Ok(total)
    }

    /// Aggregates dividend figures for a single instrument from a dividend list.
    pub fn get_dividends_by_instrument(
        &self,
        instrument: &str,
        dividend_data: &[Dividend],
    ) -> Option<DividendSummary> {
        let matching: Vec<&Dividend> = dividend_data
            .iter()
            .filter(|d| d.instrument.as_deref() == Some(instrument))
            .collect();
        let first = matching.first()?;
        let dividend = parse_f64(&first.rate);
        let total_dividend = parse_f64(&first.amount);
        let total_paid: f64 = matching.iter().map(|d| parse_f64(&d.amount)).sum();
        Some(DividendSummary {
            dividend_rate: fmt2(dividend),
            total_dividend: fmt2(total_dividend),
            amount_paid_to_date: fmt2(total_paid),
        })
    }

    /// Notifications.
    pub async fn get_notifications(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&notifications_url(false), &[]).await
    }

    /// Timestamp of the latest notification.
    pub async fn get_latest_notification(&self) -> Result<LatestNotification> {
        require_login!(self);
        self.get_regular(&notifications_url(true), &[]).await
    }

    /// Wire transfers.
    pub async fn get_wire_transfers(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&wiretransfers_url(), &[]).await
    }

    /// Margin calls (optionally for a single stock).
    pub async fn get_margin_calls(&self, symbol: Option<&str>) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        let url = margin_url();
        match symbol {
            Some(symbol) => {
                let id = self.id_for_stock(symbol).await?;
                self.get_results(&url, &[("equity_instrument_id", &id)]).await
            }
            None => self.get_results(&url, &[]).await,
        }
    }

    /// Withdraws funds to a linked bank account.
    pub async fn withdrawl_funds_to_bank_account(
        &self,
        ach_relationship: &str,
        amount: f64,
    ) -> Result<GenericRecord> {
        require_login!(self);
        let payload = [
            ("amount", amount.to_string()),
            ("direction", "withdraw".to_string()),
            ("ach_relationship", ach_relationship.to_string()),
            ("ref_id", Uuid::new_v4().to_string()),
        ];
        self.post_form(&banktransfers_url(None), &payload).await
    }

    /// Deposits funds from a linked bank account into Robinhood.
    pub async fn deposit_funds_to_robinhood_account(
        &self,
        ach_relationship: &str,
        amount: f64,
    ) -> Result<GenericRecord> {
        require_login!(self);
        let payload = [
            ("amount", amount.to_string()),
            ("direction", "deposit".to_string()),
            ("ach_relationship", ach_relationship.to_string()),
            ("ref_id", Uuid::new_v4().to_string()),
        ];
        self.post_form(&banktransfers_url(None), &payload).await
    }

    /// All linked bank accounts.
    pub async fn get_linked_bank_accounts(&self) -> Result<Vec<BankAccount>> {
        require_login!(self);
        self.get_results(&linked_url(None, false), &[]).await
    }

    /// Information for a single linked bank account.
    pub async fn get_bank_account_info(&self, id: &str) -> Result<BankAccount> {
        require_login!(self);
        self.get_regular(&linked_url(Some(id), false), &[]).await
    }

    /// Unlinks a bank account.
    pub async fn unlink_bank_account(&self, id: &str) -> Result<Value> {
        require_login!(self);
        self.post_empty_value(&linked_url(Some(id), true)).await
    }

    /// Bank transfers; pass `Some("received")` for bank-initiated transfers.
    pub async fn get_bank_transfers(
        &self,
        direction: Option<&str>,
    ) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&banktransfers_url(direction), &[]).await
    }

    /// Unified transfers.
    pub async fn get_unified_transfers(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_results(&unifiedtransfers_url(), &[]).await
    }

    /// Debit-card transactions; `card_type` may be `"pending"` or `"settled"`.
    pub async fn get_card_transactions(
        &self,
        card_type: Option<&str>,
    ) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        let url = cardtransactions_url();
        match card_type {
            Some(t) => self.get_paginated(&url, &[("type", t)]).await,
            None => self.get_paginated(&url, &[]).await,
        }
    }

    /// Stock-loan payments.
    pub async fn get_stock_loan_payments(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&stockloan_url(), &[]).await
    }

    /// Interest (sweep) payments.
    pub async fn get_interest_payments(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&interest_url(), &[]).await
    }

    /// Margin interest charges.
    pub async fn get_margin_interest(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&margininterest_url(), &[]).await
    }

    /// Subscription (Gold) fees.
    pub async fn get_subscription_fees(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&subscription_url(), &[]).await
    }

    /// Referrals.
    pub async fn get_referrals(&self) -> Result<Vec<GenericRecord>> {
        require_login!(self);
        self.get_paginated(&referral_url(), &[]).await
    }

    /// Recent day trades.
    ///
    /// Backs the `/accounts/{}/recent_day_trades/` endpoint, which exists to
    /// enforce the Pattern Day Trader (PDT) rule. The PDT requirement has since
    /// been lifted, so this is largely obsolete and the endpoint may no longer
    /// return meaningful data.
    #[deprecated(
        since = "0.1.0",
        note = "the Pattern Day Trader (PDT) requirement was lifted; day-trade tracking is obsolete and this endpoint may no longer return data"
    )]
    pub async fn get_day_trades(&self) -> Result<Value> {
        require_login!(self);
        let account = self
            .load_account_profile(None)
            .await?
            .account_number
            .ok_or_else(|| Error::not_found("account profile has no account_number"))?;
        self.get_value(&daytrades_url(&account), &[]).await
    }

    /// Documents released by Robinhood.
    pub async fn get_documents(&self) -> Result<Vec<Document>> {
        require_login!(self);
        self.get_paginated(&documents_url(), &[]).await
    }

    /// Downloads a single document and writes it as a PDF, returning its bytes.
    ///
    /// `name` defaults to Robinhood's document id; `dir_path` defaults to
    /// `robin_documents/`.
    pub async fn download_document(
        &self,
        url: &str,
        name: Option<&str>,
        dir_path: Option<&str>,
    ) -> Result<Vec<u8>> {
        require_login!(self);
        let data = self.get_bytes(url).await?;
        let name = match name {
            Some(n) => n.to_string(),
            None => url
                .get(36..)
                .and_then(|s| s.split('/').next())
                .unwrap_or("document")
                .to_string(),
        };
        let directory = dir_path.unwrap_or("robin_documents/");
        let filename = format!("{directory}{name} .pdf");
        if let Some(parent) = Path::new(&filename).parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&filename, &data)?;
        log::info!("wrote document to {filename}");
        Ok(data)
    }

    /// Downloads all documents (optionally filtered by `doctype`) as PDFs and
    /// returns the document metadata list.
    pub async fn download_all_documents(
        &self,
        doctype: Option<&str>,
        dir_path: Option<&str>,
    ) -> Result<Vec<Document>> {
        require_login!(self);
        let documents = self.get_documents().await?;
        let directory = dir_path.unwrap_or("robin_documents/");
        let mut counter = 0;
        for item in &documents {
            if let Some(dt) = doctype
                && item.kind.as_deref() != Some(dt) {
                    continue;
                }
            let Some(download_url) = &item.download_url else {
                continue;
            };
            if let Ok(data) = self.get_bytes(download_url).await {
                let name = format!(
                    "{}-{}-{}",
                    item.created_at.as_deref().unwrap_or("").chars().take(10).collect::<String>(),
                    item.kind.as_deref().unwrap_or("document"),
                    item.id.as_deref().unwrap_or("")
                );
                let filename = format!("{directory}{name}.pdf");
                if let Some(parent) = Path::new(&filename).parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&filename, &data)?;
                counter += 1;
            }
        }
        if counter == 0 {
            log::warn!("could not find files of doctype {doctype:?} to download");
        } else {
            log::info!("wrote {counter} document(s) to {directory}");
        }
        Ok(documents)
    }

    /// All watchlists (each has `id` / `display_name`).
    pub async fn get_all_watchlists(&self) -> Result<Vec<Watchlist>> {
        require_login!(self);
        self.get_results(&watchlists_url(None), &[]).await
    }

    /// Items (instruments) in a named watchlist.
    pub async fn get_watchlist_by_name(&self, name: &str) -> Result<Vec<Value>> {
        require_login!(self);
        let watchlist_id = self.watchlist_id_for_name(name).await?;
        self.get_results(&watchlists_url(Some(name)), &[("list_id", &watchlist_id)])
            .await
    }

    /// Adds tickers to a named watchlist (one POST per ticker).
    pub async fn post_symbols_to_watchlist(
        &self,
        symbols: &[&str],
        name: &str,
    ) -> Result<Vec<Value>> {
        require_login!(self);
        self.modify_watchlist(symbols, name, "create").await
    }

    /// Removes tickers from a named watchlist (one POST per ticker).
    pub async fn delete_symbols_from_watchlist(
        &self,
        symbols: &[&str],
        name: &str,
    ) -> Result<Vec<Value>> {
        require_login!(self);
        self.modify_watchlist(symbols, name, "delete").await
    }

    async fn watchlist_id_for_name(&self, name: &str) -> Result<String> {
        let watchlists = self.get_all_watchlists().await?;
        watchlists
            .into_iter()
            .find(|w| w.display_name.as_deref() == Some(name))
            .and_then(|w| w.id)
            .ok_or_else(|| Error::not_found(format!("no watchlist named {name}")))
    }

    async fn modify_watchlist(
        &self,
        symbols: &[&str],
        name: &str,
        operation: &str,
    ) -> Result<Vec<Value>> {
        let symbols = inputs_to_set(symbols);
        let refs: Vec<&str> = symbols.iter().map(String::as_str).collect();
        let ids: Vec<String> = self
            .get_instruments_by_symbols(&refs)
            .await?
            .into_iter()
            .map(|i| i.id)
            .collect();
        let watchlist_id = self.watchlist_id_for_name(name).await?;
        let url = watchlists_url(Some(name));
        let mut responses = Vec::with_capacity(ids.len());
        for id in ids {
            let payload = json!({
                watchlist_id.clone(): [{
                    "object_type": "instrument",
                    "object_id": id,
                    "operation": operation,
                }]
            });
            responses.push(self.post_json_value(&url, &payload).await?);
        }
        Ok(responses)
    }

    /// Builds a per-ticker holdings map (price, quantity, equity, P/L, ...).
    pub async fn build_holdings(&self, with_dividends: bool) -> Result<Holdings> {
        require_login!(self);
        let positions = self.get_open_stock_positions(None).await?;
        let portfolio = self.load_portfolio_profile(None).await?;
        let account = self.load_account_profile(None).await?;

        let dividend_data = if with_dividends {
            self.get_dividends().await?
        } else {
            Vec::new()
        };

        if positions.is_empty() {
            return Ok(Holdings::new());
        }

        let equity = parse_f64(&portfolio.equity);
        let total_equity = match &portfolio.extended_hours_equity {
            Some(_) => equity.max(parse_f64(&portfolio.extended_hours_equity)),
            None => equity,
        };
        let cash = parse_f64(&account.cash) + parse_f64(&account.uncleared_deposits);

        let mut holdings = Holdings::new();
        for item in positions {
            let Some(instrument_url) = item.instrument.clone() else {
                continue;
            };
            match self
                .holding_for_position(&item, &instrument_url, total_equity, cash)
                .await
            {
                Ok((symbol, mut holding)) => {
                    if with_dividends
                        && let Some(summary) =
                            self.get_dividends_by_instrument(&instrument_url, &dividend_data)
                        {
                            holding.dividend_rate = Some(summary.dividend_rate);
                            holding.total_dividend = Some(summary.total_dividend);
                            holding.amount_paid_to_date = Some(summary.amount_paid_to_date);
                        }
                    holdings.insert(symbol, holding);
                }
                // Mirrors the Python `except: pass` — skip positions we can't price.
                Err(_) => continue,
            }
        }
        Ok(holdings)
    }

    async fn holding_for_position(
        &self,
        item: &Position,
        instrument_url: &str,
        total_equity: f64,
        cash: f64,
    ) -> Result<(String, Holding)> {
        let instrument = self.get_instrument_by_url(instrument_url).await?;
        let symbol = instrument
            .symbol
            .clone()
            .ok_or_else(|| Error::not_found("instrument has no symbol"))?;
        let fundamentals = self.get_fundamentals(&[&symbol]).await?;
        let fundamental = fundamentals
            .into_iter()
            .next()
            .ok_or_else(|| Error::not_found("no fundamentals"))?;
        let price = self
            .get_latest_price(&[&symbol], None, true)
            .await?
            .into_iter()
            .next()
            .flatten()
            .ok_or_else(|| Error::not_found("no price"))?;
        let price_f = price.parse::<f64>().unwrap_or(0.0);
        let quantity = item.quantity.clone().unwrap_or_default();
        let quantity_f = quantity.parse::<f64>().unwrap_or(0.0);
        let avg_buy = parse_f64(&item.average_buy_price);
        let intraday_avg = parse_f64(&item.intraday_average_buy_price);

        let equity = quantity_f * price_f;
        let equity_change = equity - (quantity_f * avg_buy);
        let denom = total_equity - cash;
        let percentage = if denom != 0.0 {
            quantity_f * price_f * 100.0 / denom
        } else {
            0.0
        };
        let percent_change = if avg_buy == 0.0 {
            0.0
        } else {
            (price_f - avg_buy) * 100.0 / avg_buy
        };
        let intraday_percent_change = if intraday_avg == 0.0 {
            0.0
        } else {
            (price_f - intraday_avg) * 100.0 / intraday_avg
        };
        let name = self.get_name_by_symbol(&symbol).await?;

        let holding = Holding {
            price,
            quantity,
            average_buy_price: item.average_buy_price.clone().unwrap_or_default(),
            equity: fmt2(equity),
            percent_change: fmt2(percent_change),
            intraday_percent_change: fmt2(intraday_percent_change),
            equity_change: fmt2(equity_change),
            kind: instrument.kind.clone().unwrap_or_default(),
            name,
            id: instrument.id.clone(),
            pe_ratio: fundamental.pe_ratio.clone().unwrap_or_default(),
            percentage: fmt2(percentage),
            dividend_rate: None,
            total_dividend: None,
            amount_paid_to_date: None,
        };
        Ok((symbol, holding))
    }

    /// Builds a summary of total equity, cash, and dividend total.
    pub async fn build_user_profile(
        &self,
        account_number: Option<&str>,
    ) -> Result<UserAccountSummary> {
        require_login!(self);
        let portfolio = self.load_portfolio_profile(account_number).await?;
        let account = self.load_account_profile(account_number).await?;
        let cash = account.portfolio_cash.as_deref().map(|c| {
            let v = c.parse::<f64>().unwrap_or(0.0);
            fmt2(v)
        });
        let dividend_total = self.get_total_dividends().await.unwrap_or(0.0);
        Ok(UserAccountSummary {
            equity: portfolio.equity,
            extended_hours_equity: portfolio.extended_hours_equity,
            cash,
            dividend_total,
        })
    }

    // ------------------------------- tax lots --------------------------------

    /// Open tax lots for a stock position (one entry per purchase still held).
    pub async fn get_tax_lots(
        &self,
        symbol: &str,
        account_number: Option<&str>,
    ) -> Result<Vec<TaxLot>> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let instrument_id = self
            .get_instruments_by_symbols(&[&symbol])
            .await?
            .into_iter()
            .next()
            .map(|i| i.id)
            .ok_or_else(|| Error::not_found(format!("no instrument for {symbol}")))?;
        let account = self.account_number_or_default(account_number).await?;
        let price = self
            .get_latest_price(&[&symbol], None, true)
            .await?
            .into_iter()
            .next()
            .flatten()
            .and_then(|p| p.parse::<f64>().ok())
            .map(|p| format!("{}", round_price(p)));
        let mut query: Vec<(&str, &str)> = vec![
            ("sort_type", "date"),
            ("sort_direction", "DESC"),
            ("fetch_max_abs_values", "true"),
        ];
        if let Some(p) = &price {
            query.push(("price", p));
        }
        self.get_paginated(&tax_lots_open_url(&account, &instrument_id), &query).await
    }

    /// The tax lots selected when placing a sell-by-lot order.
    pub async fn get_selected_tax_lots(
        &self,
        order_id: &str,
        account_number: Option<&str>,
    ) -> Result<Vec<SelectedTaxLot>> {
        require_login!(self);
        let account = self.account_number_or_default(account_number).await?;
        self.get_paginated(
            &tax_lots_selected_url(order_id),
            &[("account_number", &account), ("fetch_max_abs_values", "true")],
        )
        .await
    }

    /// The closed/settled tax lots for a sell order (empty until settled).
    pub async fn get_closed_tax_lots(
        &self,
        order_id: &str,
        account_number: Option<&str>,
    ) -> Result<Vec<ClosedTaxLot>> {
        require_login!(self);
        let account = self.account_number_or_default(account_number).await?;
        self.get_paginated(
            &tax_lots_closed_url(order_id),
            &[("account_number", &account), ("fetch_max_abs_values", "true")],
        )
        .await
    }

    /// Resolves an account number, falling back to the default account profile.
    pub(crate) async fn account_number_or_default(
        &self,
        account_number: Option<&str>,
    ) -> Result<String> {
        match account_number {
            Some(a) => Ok(a.to_string()),
            None => self
                .load_account_profile(None)
                .await?
                .account_number
                .ok_or_else(|| Error::not_found("account profile has no account_number")),
        }
    }
}
