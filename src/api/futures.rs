//! `futures.py` (v2) — futures contracts, quotes, orders, and P&L helpers.
//!
//! Futures endpoints require the `Rh-Contract-Protected` header and use
//! cursor-based pagination (not the URL-`next` pagination of the other APIs).

use serde_json::Value;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{FuturesContract, FuturesOrder, FuturesPnl, FuturesPnlTotals, FuturesQuote};
use crate::urls::{futures_account_url, futures_contract_url, futures_orders_url, futures_quotes_url};
use crate::util::normalize_symbol;

/// The header every futures request must carry.
const FUTURES_HEADER: &[(&str, &str)] = &[("Rh-Contract-Protected", "true")];

impl Client {
    /// Resolves a futures symbol (e.g. `"ESH26"`) to its contract id.
    pub async fn id_for_futures_contract(&self, symbol: &str) -> Result<Option<String>> {
        let symbol = normalize_symbol(symbol);
        let data = self
            .get_value_with_headers(&futures_contract_url(&symbol), &[], FUTURES_HEADER)
            .await?;
        Ok(data
            .get("result")
            .and_then(|r| r.get("id"))
            .and_then(|v| v.as_str())
            .map(str::to_string))
    }

    /// Contract details for a futures symbol.
    pub async fn get_futures_contract(&self, symbol: &str) -> Result<Option<FuturesContract>> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let data = self
            .get_value_with_headers(&futures_contract_url(&symbol), &[], FUTURES_HEADER)
            .await?;
        match data.get("result") {
            Some(result) if !result.is_null() => Ok(Some(serde_json::from_value(result.clone())?)),
            _ => Ok(None),
        }
    }

    /// Contract details for multiple futures symbols (skips unknown ones).
    pub async fn get_futures_contracts_by_symbols(
        &self,
        symbols: &[&str],
    ) -> Result<Vec<FuturesContract>> {
        require_login!(self);
        let mut out = Vec::new();
        for symbol in symbols {
            if let Some(contract) = self.get_futures_contract(symbol).await? {
                out.push(contract);
            }
        }
        Ok(out)
    }

    /// Real-time quote for a futures contract id.
    pub async fn get_futures_quote_by_id(&self, contract_id: &str) -> Result<Option<FuturesQuote>> {
        require_login!(self);
        let data = self
            .get_value_with_headers(&futures_quotes_url(), &[("ids", contract_id)], FUTURES_HEADER)
            .await?;
        // The futures quotes API returns `{data: [{data: {...}}]}`.
        let quote = data
            .get("data")
            .and_then(|d| d.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("data"))
            .cloned();
        match quote {
            Some(q) if !q.is_null() => Ok(Some(serde_json::from_value(q)?)),
            _ => Ok(None),
        }
    }

    /// Real-time quote for a futures symbol.
    pub async fn get_futures_quote(&self, symbol: &str) -> Result<Option<FuturesQuote>> {
        require_login!(self);
        match self.id_for_futures_contract(symbol).await? {
            Some(id) => self.get_futures_quote_by_id(&id).await,
            None => {
                log::warn!("could not find a futures contract for {symbol}");
                Ok(None)
            }
        }
    }

    /// Quotes for multiple futures symbols.
    pub async fn get_futures_quotes(&self, symbols: &[&str]) -> Result<Vec<FuturesQuote>> {
        require_login!(self);
        let mut ids = Vec::new();
        for symbol in symbols {
            if let Some(id) = self.id_for_futures_contract(symbol).await? {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let joined = ids.join(",");
        let data = self
            .get_value_with_headers(&futures_quotes_url(), &[("ids", &joined)], FUTURES_HEADER)
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = data.get("data").and_then(|d| d.as_array()) {
            for item in arr {
                if let Some(q) = item.get("data").filter(|q| !q.is_null()) {
                    out.push(serde_json::from_value(q.clone())?);
                }
            }
        }
        Ok(out)
    }

    /// The account id of the user's `FUTURES` account, if any.
    pub async fn get_futures_account_id(&self) -> Result<Option<String>> {
        require_login!(self);
        let data = self
            .get_value_with_headers(&futures_account_url(), &[], FUTURES_HEADER)
            .await?;
        if let Some(arr) = data.get("results").and_then(|r| r.as_array()) {
            for account in arr {
                if account.get("accountType").and_then(|v| v.as_str()) == Some("FUTURES") {
                    return Ok(account.get("id").and_then(|v| v.as_str()).map(str::to_string));
                }
            }
        }
        Ok(None)
    }

    /// All historical futures orders (cursor-paginated).
    pub async fn get_all_futures_orders(
        &self,
        account_id: Option<&str>,
    ) -> Result<Vec<FuturesOrder>> {
        require_login!(self);
        self.fetch_futures_orders(account_id, None).await
    }

    /// All filled futures orders (cursor-paginated).
    pub async fn get_filled_futures_orders(
        &self,
        account_id: Option<&str>,
    ) -> Result<Vec<FuturesOrder>> {
        require_login!(self);
        self.fetch_futures_orders(account_id, Some("FILLED")).await
    }

    /// Info for a single futures order id.
    pub async fn get_futures_order_info(
        &self,
        order_id: &str,
        account_id: Option<&str>,
    ) -> Result<Option<FuturesOrder>> {
        require_login!(self);
        let orders = self.get_all_futures_orders(account_id).await?;
        Ok(orders.into_iter().find(|o| o.order_id.as_deref() == Some(order_id)))
    }

    /// Current futures positions.
    ///
    /// The positions endpoint has not been identified in the Robinhood API yet
    /// (it is a placeholder upstream too), so this returns an error rather than
    /// fabricating data.
    pub async fn get_futures_positions(&self, _account_id: Option<&str>) -> Result<Vec<Value>> {
        require_login!(self);
        Err(Error::not_found(
            "futures positions endpoint is not yet available in the Robinhood API",
        ))
    }

    async fn fetch_futures_orders(
        &self,
        account_id: Option<&str>,
        order_state: Option<&str>,
    ) -> Result<Vec<FuturesOrder>> {
        let account_id = match account_id {
            Some(a) => a.to_string(),
            None => self.get_futures_account_id().await?.ok_or_else(|| {
                Error::not_found("could not auto-detect a futures account id; pass account_id")
            })?,
        };
        let url = futures_orders_url(&account_id);
        let mut all = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut query: Vec<(&str, &str)> = vec![("contractType", "OUTRIGHT")];
            if let Some(state) = order_state {
                query.push(("orderState", state));
            }
            if let Some(c) = &cursor {
                query.push(("cursor", c));
            }
            let data = self.get_value_with_headers(&url, &query, FUTURES_HEADER).await?;
            let Some(results) = data.get("results").and_then(|r| r.as_array()) else {
                break;
            };
            for item in results {
                all.push(serde_json::from_value(item.clone())?);
            }
            match data.get("next").and_then(|v| v.as_str()) {
                Some(next) if !next.is_empty() => cursor = Some(next.to_string()),
                _ => break,
            }
        }
        Ok(all)
    }
}

/// Extracts a numeric amount from a (possibly nested `{amount: ..}`) futures field.
fn extract_amount(field: &Value) -> f64 {
    match field {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse().unwrap_or(0.0),
        Value::Object(map) => map.get("amount").map(extract_amount).unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Extracts the realized-P&L and fee figures from a single futures order.
pub fn extract_futures_pnl(order: &FuturesOrder) -> FuturesPnl {
    let mut pnl = FuturesPnl::default();
    if let Some(Value::Object(obj)) = &order.realized_pnl {
        if let Some(v) = obj.get("realizedPnl") {
            pnl.realized_pnl = extract_amount(v);
        }
        if let Some(v) = obj.get("realizedPnlWithoutFees") {
            pnl.realized_pnl_without_fees = extract_amount(v);
        }
    }
    if let Some(v) = &order.total_fee {
        pnl.total_fee = extract_amount(v);
    }
    if let Some(v) = &order.total_commission {
        pnl.total_commission = extract_amount(v);
    }
    if let Some(v) = &order.total_gold_savings {
        pnl.total_gold_savings = extract_amount(v);
    }
    pnl
}

/// Aggregates realized P&L across futures orders.
///
/// Only `CLOSING` orders contribute, to avoid double-counting (opening orders
/// carry `realizedPnl = -fees`).
pub fn calculate_total_futures_pnl(orders: &[FuturesOrder]) -> FuturesPnlTotals {
    let mut totals = FuturesPnlTotals::default();
    for order in orders {
        if order.position_effect_at_placement_time.as_deref() != Some("CLOSING") {
            continue;
        }
        let pnl = extract_futures_pnl(order);
        totals.total_pnl += pnl.realized_pnl;
        totals.total_pnl_without_fees += pnl.realized_pnl_without_fees;
        totals.total_fees += pnl.total_fee;
        totals.total_commissions += pnl.total_commission;
        totals.total_gold_savings += pnl.total_gold_savings;
        totals.num_orders += 1;
    }
    totals
}
