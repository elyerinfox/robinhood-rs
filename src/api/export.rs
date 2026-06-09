//! `export.py` — write completed stock/option/crypto orders to CSV files.

use std::path::{Path, PathBuf};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::OptionInstrument;

fn csv_err(e: csv::Error) -> Error {
    Error::Io(std::io::Error::other(e))
}

/// Builds an absolute CSV path from a directory, optional file name, and order type.
fn create_absolute_csv(dir_path: &str, file_name: Option<&str>, order_type: &str) -> PathBuf {
    let directory = PathBuf::from(dir_path);
    let name = match file_name {
        Some(name) => Path::new(name).with_extension("csv"),
        None => {
            let date = chrono::Local::now().format("%b-%d-%Y");
            PathBuf::from(format!("{order_type}_orders_{date}.csv"))
        }
    };
    directory.join(name)
}

impl Client {
    /// Writes all completed (filled or partially-cancelled) stock orders to CSV.
    pub async fn export_completed_stock_orders(
        &self,
        dir_path: &str,
        file_name: Option<&str>,
    ) -> Result<PathBuf> {
        require_login!(self);
        let path = create_absolute_csv(dir_path, file_name, "stock");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let orders = self.get_all_stock_orders(None, None).await?;
        let mut writer = csv::Writer::from_path(&path).map_err(csv_err)?;
        writer
            .write_record(["symbol", "date", "order_type", "side", "fees", "quantity", "average_price"])
            .map_err(csv_err)?;

        for order in &orders {
            let state = order.state.as_deref().unwrap_or("");
            if state == "cancelled" && !order.executions.is_empty() {
                let symbol = self.symbol_for_instrument(order.instrument.as_deref()).await;
                for partial in &order.executions {
                    writer
                        .write_record([
                            symbol.as_str(),
                            partial.timestamp.as_deref().unwrap_or(""),
                            order.kind.as_deref().unwrap_or(""),
                            order.side.as_deref().unwrap_or(""),
                            order.fees.as_deref().unwrap_or(""),
                            partial.quantity.as_deref().unwrap_or(""),
                            partial.price.as_deref().unwrap_or(""),
                        ])
                        .map_err(csv_err)?;
                }
            }
            if state == "filled" && order.cancel.is_none() {
                let symbol = self.symbol_for_instrument(order.instrument.as_deref()).await;
                writer
                    .write_record([
                        symbol.as_str(),
                        order.last_transaction_at.as_deref().unwrap_or(""),
                        order.kind.as_deref().unwrap_or(""),
                        order.side.as_deref().unwrap_or(""),
                        order.fees.as_deref().unwrap_or(""),
                        order.quantity.as_deref().unwrap_or(""),
                        order.average_price.as_deref().unwrap_or(""),
                    ])
                    .map_err(csv_err)?;
            }
        }
        writer.flush()?;
        Ok(path)
    }

    /// Writes all completed crypto orders to CSV.
    pub async fn export_completed_crypto_orders(
        &self,
        dir_path: &str,
        file_name: Option<&str>,
    ) -> Result<PathBuf> {
        require_login!(self);
        let path = create_absolute_csv(dir_path, file_name, "crypto");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let orders = self.get_all_crypto_orders().await?;
        let mut writer = csv::Writer::from_path(&path).map_err(csv_err)?;
        writer
            .write_record(["symbol", "date", "order_type", "side", "fees", "quantity", "average_price"])
            .map_err(csv_err)?;

        for order in &orders {
            if order.state.as_deref() == Some("filled") && order.cancel_url.is_none() {
                let symbol = match &order.currency_pair_id {
                    Some(id) => self
                        .get_crypto_quote_from_id(id)
                        .await
                        .ok()
                        .and_then(|q| q.symbol)
                        .unwrap_or_default(),
                    None => String::new(),
                };
                let fees = order
                    .fees
                    .as_ref()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "0.0".to_string());
                writer
                    .write_record([
                        symbol.as_str(),
                        order.last_transaction_at.as_deref().unwrap_or(""),
                        order.kind.as_deref().unwrap_or(""),
                        order.side.as_deref().unwrap_or(""),
                        fees.as_str(),
                        order.quantity.as_deref().unwrap_or(""),
                        order.average_price.as_deref().unwrap_or(""),
                    ])
                    .map_err(csv_err)?;
            }
        }
        writer.flush()?;
        Ok(path)
    }

    /// Writes all completed option orders to CSV (one row per leg).
    pub async fn export_completed_option_orders(
        &self,
        dir_path: &str,
        file_name: Option<&str>,
    ) -> Result<PathBuf> {
        require_login!(self);
        let path = create_absolute_csv(dir_path, file_name, "option");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let orders = self.get_all_option_orders(None, None).await?;
        let mut writer = csv::Writer::from_path(&path).map_err(csv_err)?;
        writer
            .write_record([
                "chain_symbol",
                "expiration_date",
                "strike_price",
                "option_type",
                "side",
                "order_created_at",
                "direction",
                "order_quantity",
                "order_type",
                "opening_strategy",
                "closing_strategy",
                "price",
                "processed_quantity",
            ])
            .map_err(csv_err)?;

        for order in &orders {
            if order.state.as_deref() != Some("filled") {
                continue;
            }
            for leg in &order.legs {
                let instrument = match &leg.option {
                    Some(url) => self.get_regular::<OptionInstrument>(url, &[]).await.ok(),
                    None => None,
                };
                let (expiration, strike, opt_type) = match &instrument {
                    Some(i) => (
                        i.expiration_date.clone().unwrap_or_default(),
                        i.strike_price.clone().unwrap_or_default(),
                        i.kind.clone().unwrap_or_default(),
                    ),
                    None => (String::new(), String::new(), String::new()),
                };
                writer
                    .write_record([
                        order.chain_symbol.as_deref().unwrap_or(""),
                        expiration.as_str(),
                        strike.as_str(),
                        opt_type.as_str(),
                        leg.side.as_deref().unwrap_or(""),
                        order.created_at.as_deref().unwrap_or(""),
                        order.direction.as_deref().unwrap_or(""),
                        order.quantity.as_deref().unwrap_or(""),
                        order.kind.as_deref().unwrap_or(""),
                        order.opening_strategy.as_deref().unwrap_or(""),
                        order.closing_strategy.as_deref().unwrap_or(""),
                        order.price.as_deref().unwrap_or(""),
                        order.processed_quantity.as_deref().unwrap_or(""),
                    ])
                    .map_err(csv_err)?;
            }
        }
        writer.flush()?;
        Ok(path)
    }

    /// Resolves a stock symbol from an instrument url (empty string on failure).
    async fn symbol_for_instrument(&self, instrument: Option<&str>) -> String {
        match instrument {
            Some(url) => self.get_symbol_by_url(url).await.unwrap_or_default(),
            None => String::new(),
        }
    }
}
