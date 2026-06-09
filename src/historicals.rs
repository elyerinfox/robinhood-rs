//! Strongly-typed parameters for historical-data requests, with capability
//! validation.
//!
//! Robinhood only serves certain `interval`/`span` combinations, and they
//! differ by asset class (the stock matrix below is verified against the live
//! API). These enums replace stringly-typed parameters, parse/validate user
//! input via [`FromStr`]/[`TryFrom`], and expose the capability matrix
//! ([`Interval::stock_spans`]).

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// Candle interval for historical price data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interval {
    /// 15 seconds (crypto only).
    FifteenSecond,
    /// 5 minutes.
    FiveMinute,
    /// 10 minutes.
    TenMinute,
    /// 1 hour.
    Hour,
    /// 1 day.
    Day,
    /// 1 week.
    Week,
}

/// The time range a historical request spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Span {
    /// 1 hour (crypto only).
    Hour,
    /// 1 day.
    Day,
    /// 1 week.
    Week,
    /// 1 month.
    Month,
    /// 3 months.
    ThreeMonth,
    /// 1 year.
    Year,
    /// 5 years.
    FiveYear,
    /// All available history (portfolio only).
    All,
}

/// Which trading session the data covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bounds {
    /// 24/7 (crypto only).
    TwentyFourSeven,
    /// Extended hours.
    Extended,
    /// Regular hours.
    Regular,
    /// Trading hours.
    Trading,
}

impl Interval {
    /// The Robinhood API string (e.g. `"5minute"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Interval::FifteenSecond => "15second",
            Interval::FiveMinute => "5minute",
            Interval::TenMinute => "10minute",
            Interval::Hour => "hour",
            Interval::Day => "day",
            Interval::Week => "week",
        }
    }

    /// Spans Robinhood accepts with this interval for **stock** historicals
    /// (verified empirically: finer intervals only pair with shorter spans).
    pub fn stock_spans(self) -> &'static [Span] {
        match self {
            Interval::FiveMinute | Interval::TenMinute => &[Span::Day, Span::Week],
            Interval::Hour => &[Span::Day, Span::Week, Span::Month, Span::ThreeMonth, Span::Year],
            Interval::Day => {
                &[Span::Week, Span::Month, Span::ThreeMonth, Span::Year, Span::FiveYear]
            }
            Interval::Week => &[Span::Month, Span::ThreeMonth, Span::Year, Span::FiveYear],
            Interval::FifteenSecond => &[],
        }
    }

    /// Whether this interval/span pair is valid for stock historicals.
    pub fn supports_stock_span(self, span: Span) -> bool {
        self.stock_spans().contains(&span)
    }
}

impl Span {
    /// The Robinhood API string (e.g. `"3month"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Span::Hour => "hour",
            Span::Day => "day",
            Span::Week => "week",
            Span::Month => "month",
            Span::ThreeMonth => "3month",
            Span::Year => "year",
            Span::FiveYear => "5year",
            Span::All => "all",
        }
    }
}

impl Bounds {
    /// The Robinhood API string (e.g. `"24_7"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Bounds::TwentyFourSeven => "24_7",
            Bounds::Extended => "extended",
            Bounds::Regular => "regular",
            Bounds::Trading => "trading",
        }
    }
}

macro_rules! impl_string_conv {
    ($ty:ty, $label:literal, $expected:literal, { $($s:literal => $variant:expr),+ $(,)? }) => {
        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
        impl FromStr for $ty {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self> {
                match s.trim() {
                    $($s => Ok($variant),)+
                    other => Err(Error::invalid(format!(
                        "invalid {} {:?}; expected one of: {}",
                        $label, other, $expected
                    ))),
                }
            }
        }
        impl TryFrom<&str> for $ty {
            type Error = Error;
            fn try_from(s: &str) -> Result<Self> {
                s.parse()
            }
        }
    };
}

impl_string_conv!(Interval, "interval", "15second, 5minute, 10minute, hour, day, week", {
    "15second" => Interval::FifteenSecond,
    "5minute" => Interval::FiveMinute,
    "10minute" => Interval::TenMinute,
    "hour" => Interval::Hour,
    "day" => Interval::Day,
    "week" => Interval::Week,
});

impl_string_conv!(Span, "span", "hour, day, week, month, 3month, year, 5year, all", {
    "hour" => Span::Hour,
    "day" => Span::Day,
    "week" => Span::Week,
    "month" => Span::Month,
    "3month" => Span::ThreeMonth,
    "year" => Span::Year,
    "5year" => Span::FiveYear,
    "all" => Span::All,
});

impl_string_conv!(Bounds, "bounds", "24_7, extended, regular, trading", {
    "24_7" => Bounds::TwentyFourSeven,
    "extended" => Bounds::Extended,
    "regular" => Bounds::Regular,
    "trading" => Bounds::Trading,
});

const OPTION_SPANS: &[Span] = &[Span::Day, Span::Week, Span::Year, Span::FiveYear];
const CRYPTO_SPANS: &[Span] = &[
    Span::Hour,
    Span::Day,
    Span::Week,
    Span::Month,
    Span::ThreeMonth,
    Span::Year,
    Span::FiveYear,
];
const PORTFOLIO_INTERVALS: &[Interval] = &[
    Interval::FiveMinute,
    Interval::TenMinute,
    Interval::Hour,
    Interval::Day,
    Interval::Week,
];
const PORTFOLIO_SPANS: &[Span] = &[
    Span::Day,
    Span::Week,
    Span::Month,
    Span::ThreeMonth,
    Span::Year,
    Span::FiveYear,
    Span::All,
];

fn spans_csv(spans: &[Span]) -> String {
    spans.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
}

fn reject_247(bounds: Bounds) -> Result<()> {
    if bounds == Bounds::TwentyFourSeven {
        return Err(Error::invalid("24_7 bounds are only valid for crypto"));
    }
    Ok(())
}

fn extended_requires_day(bounds: Bounds, span: Span) -> Result<()> {
    if matches!(bounds, Bounds::Extended | Bounds::Trading) && span != Span::Day {
        return Err(Error::invalid(
            "extended/trading bounds can only be used with span = day",
        ));
    }
    Ok(())
}

pub(crate) fn validate_stock_historicals(
    interval: Interval,
    span: Span,
    bounds: Bounds,
) -> Result<()> {
    reject_247(bounds)?;
    if interval == Interval::FifteenSecond {
        return Err(Error::invalid("15second interval is only valid for crypto"));
    }
    if !interval.supports_stock_span(span) {
        return Err(Error::invalid(format!(
            "interval {interval} is not valid with span {span} for stock historicals; allowed spans: {}",
            spans_csv(interval.stock_spans())
        )));
    }
    extended_requires_day(bounds, span)
}

pub(crate) fn validate_option_historicals(
    interval: Interval,
    span: Span,
    bounds: Bounds,
) -> Result<()> {
    reject_247(bounds)?;
    if interval == Interval::FifteenSecond {
        return Err(Error::invalid("15second interval is only valid for crypto"));
    }
    if !OPTION_SPANS.contains(&span) {
        return Err(Error::invalid(format!(
            "span {span} is not valid for option historicals; allowed spans: {}",
            spans_csv(OPTION_SPANS)
        )));
    }
    Ok(())
}

pub(crate) fn validate_crypto_historicals(span: Span, bounds: Bounds) -> Result<()> {
    if !CRYPTO_SPANS.contains(&span) {
        return Err(Error::invalid(format!(
            "span {span} is not valid for crypto historicals; allowed spans: {}",
            spans_csv(CRYPTO_SPANS)
        )));
    }
    extended_requires_day(bounds, span)
}

pub(crate) fn validate_portfolio_historicals(
    interval: Option<Interval>,
    span: Span,
    bounds: Bounds,
) -> Result<()> {
    reject_247(bounds)?;
    match interval {
        None if span != Span::All => {
            return Err(Error::invalid("interval may only be None when span = all"));
        }
        Some(iv) if !PORTFOLIO_INTERVALS.contains(&iv) => {
            return Err(Error::invalid(format!(
                "interval {iv} is not valid for portfolio historicals"
            )));
        }
        _ => {}
    }
    if !PORTFOLIO_SPANS.contains(&span) {
        return Err(Error::invalid(format!(
            "span {span} is not valid for portfolio historicals; allowed spans: {}",
            spans_csv(PORTFOLIO_SPANS)
        )));
    }
    extended_requires_day(bounds, span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_round_trips() {
        assert_eq!("5minute".parse::<Interval>().unwrap(), Interval::FiveMinute);
        assert_eq!(" 15second ".parse::<Interval>().unwrap(), Interval::FifteenSecond);
        assert_eq!("3month".parse::<Span>().unwrap(), Span::ThreeMonth);
        assert_eq!("24_7".parse::<Bounds>().unwrap(), Bounds::TwentyFourSeven);
        assert_eq!(Interval::FiveMinute.as_str(), "5minute");
        assert_eq!(Span::FiveYear.as_str(), "5year");
        assert!("1minute".parse::<Interval>().is_err());
        assert!(Bounds::try_from("nope").is_err());
    }

    #[test]
    fn stock_capability_matrix() {
        assert!(Interval::FiveMinute.supports_stock_span(Span::Week));
        assert!(!Interval::FiveMinute.supports_stock_span(Span::Year));
        assert!(Interval::Day.supports_stock_span(Span::FiveYear));
        assert!(!Interval::FifteenSecond.supports_stock_span(Span::Day));
    }

    #[test]
    fn validates_stock_combos() {
        assert!(validate_stock_historicals(Interval::FiveMinute, Span::Week, Bounds::Regular).is_ok());
        // fine interval + long span (the empirically-confirmed 400 case)
        assert!(validate_stock_historicals(Interval::FiveMinute, Span::Year, Bounds::Regular).is_err());
        // 15second / 24_7 are crypto-only
        assert!(validate_stock_historicals(Interval::FifteenSecond, Span::Day, Bounds::Regular).is_err());
        assert!(validate_stock_historicals(Interval::Hour, Span::Day, Bounds::TwentyFourSeven).is_err());
        // extended/trading require span = day
        assert!(validate_stock_historicals(Interval::Day, Span::Year, Bounds::Extended).is_err());
    }

    #[test]
    fn validates_crypto_and_portfolio() {
        assert!(validate_crypto_historicals(Span::Hour, Bounds::TwentyFourSeven).is_ok());
        assert!(validate_crypto_historicals(Span::All, Bounds::Regular).is_err());
        assert!(validate_portfolio_historicals(None, Span::All, Bounds::Regular).is_ok());
        assert!(validate_portfolio_historicals(None, Span::Week, Bounds::Regular).is_err());
        assert!(validate_portfolio_historicals(Some(Interval::Day), Span::Year, Bounds::Regular).is_ok());
    }
}
