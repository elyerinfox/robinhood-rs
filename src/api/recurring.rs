//! `recurring_investments.py` (v2) — manage recurring investment schedules.
//!
//! Robinhood updates/cancels schedules with `PATCH` (cancel = PATCH
//! `state="deleted"`), so these use [`Client::patch_json_value`].

use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{NextInvestmentDate, RecurringInvestment};
use crate::urls::{next_investment_date_url, recurring_schedules_url};
use crate::util::normalize_symbol;

impl Client {
    /// All recurring investment schedules, optionally filtered by asset type
    /// (e.g. `&["equity", "crypto"]`).
    pub async fn get_recurring_investments(
        &self,
        account_number: Option<&str>,
        asset_types: &[&str],
    ) -> Result<Vec<RecurringInvestment>> {
        require_login!(self);
        self.get_paginated(
            &recurring_schedules_url(account_number, None, asset_types),
            &[],
        )
        .await
    }

    /// Creates a recurring investment schedule.
    ///
    /// `frequency` is `daily`/`weekly`/`biweekly`/`monthly`; `start_date` is
    /// `YYYY-MM-DD` (defaults to today); `source_of_funds` is `buying_power` or
    /// `ach_relationship`.
    pub async fn create_recurring_investment(
        &self,
        symbol: &str,
        amount: f64,
        frequency: &str,
        start_date: Option<&str>,
        account_number: Option<&str>,
        source_of_funds: &str,
    ) -> Result<RecurringInvestment> {
        require_login!(self);
        let symbol = normalize_symbol(symbol);
        let account = self.account_number_or_default(account_number).await?;
        let instrument_id = self
            .get_instruments_by_symbols(&[&symbol])
            .await?
            .into_iter()
            .next()
            .map(|i| i.id)
            .ok_or_else(|| Error::not_found(format!("no instrument for {symbol}")))?;
        let start_date = match start_date {
            Some(d) => d.to_string(),
            None => chrono::Local::now().format("%Y-%m-%d").to_string(),
        };
        let payload = json!({
            "account_number": account,
            "ach_relationship_id": Value::Null,
            "amount": {"amount": format!("{amount}"), "currency_code": "USD"},
            "direct_deposit_relationship_id": Value::Null,
            "frequency": frequency,
            "investment_asset": {
                "asset_id": instrument_id,
                "asset_symbol": symbol,
                "asset_type": "equity",
            },
            "is_backup_ach_enabled": false,
            "percentage_of_direct_deposit": Value::Null,
            "ref_id": Uuid::new_v4().to_string(),
            "source_of_funds": source_of_funds,
            "start_date": start_date,
        });
        self.post_json(&recurring_schedules_url(Some(&account), None, &[]), &payload)
            .await
    }

    /// Updates fields on an existing recurring investment (PATCH). `state` may be
    /// `active` or `paused`.
    pub async fn update_recurring_investment(
        &self,
        schedule_id: &str,
        amount: Option<f64>,
        frequency: Option<&str>,
        state: Option<&str>,
        start_date: Option<&str>,
    ) -> Result<RecurringInvestment> {
        require_login!(self);
        let mut payload = Map::new();
        if let Some(a) = amount {
            payload.insert(
                "amount".into(),
                json!({"amount": format!("{a}"), "currency_code": "USD"}),
            );
        }
        if let Some(f) = frequency {
            payload.insert("frequency".into(), json!(f));
        }
        if let Some(s) = state {
            payload.insert("state".into(), json!(s));
        }
        if let Some(d) = start_date {
            payload.insert("start_date".into(), json!(d));
        }
        if payload.is_empty() {
            return Err(Error::invalid("no fields to update"));
        }
        self.patch_recurring(schedule_id, Value::Object(payload)).await
    }

    /// Cancels a recurring investment (PATCH `state="deleted"`).
    pub async fn cancel_recurring_investment(
        &self,
        schedule_id: &str,
    ) -> Result<RecurringInvestment> {
        require_login!(self);
        self.patch_recurring(schedule_id, json!({"state": "deleted"})).await
    }

    /// The next investment date for a frequency and start date (`YYYY-MM-DD`,
    /// defaults to today).
    pub async fn get_next_investment_date(
        &self,
        frequency: &str,
        start_date: Option<&str>,
    ) -> Result<NextInvestmentDate> {
        require_login!(self);
        let start_date = match start_date {
            Some(d) => d.to_string(),
            None => chrono::Local::now().format("%Y-%m-%d").to_string(),
        };
        self.get_regular(&next_investment_date_url(frequency, &start_date), &[])
            .await
    }

    async fn patch_recurring(
        &self,
        schedule_id: &str,
        payload: Value,
    ) -> Result<RecurringInvestment> {
        let url = recurring_schedules_url(None, Some(schedule_id), &[]);
        let body = self.patch_json_value(&url, &payload).await?;
        // A 204 (no body) deserializes from an empty object.
        let body = if body.is_null() { json!({}) } else { body };
        Ok(serde_json::from_value(body)?)
    }
}
