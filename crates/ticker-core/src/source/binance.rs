use crate::quote::Quote;
use crate::source::{FetchError, QuoteSource};
use rust_decimal::Decimal;
use serde::Deserialize;

pub struct Binance;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct TickerResponse {
    symbol: String,
    last_price: Decimal,
    price_change_percent: Decimal,
}

impl TryFrom<TickerResponse> for Quote {
    type Error = FetchError;

    fn try_from(value: TickerResponse) -> Result<Self, Self::Error> {
        let symbol = value
            .symbol
            .strip_suffix("USDT")
            .ok_or_else(|| FetchError::UnsupportedSymbol(value.symbol.clone()))?;

        let quote = Quote::new(
            format!("{}/USDT", symbol),
            value.last_price.normalize(),
            value.price_change_percent.normalize(),
        );

        Ok(quote)
    }
}

impl QuoteSource for Binance {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
        let symbols = normalize_symbols(symbols).join(",");

        let response = reqwest::get(format!(
            "https://api.binance.com/api/v3/ticker/24hr?symbols=[{}]",
            symbols
        ))
        .await?;

        if response.status() == reqwest::StatusCode::BAD_REQUEST {
            return Err(FetchError::UnknownSymbol(symbols));
        }

        let tickers = response
            .error_for_status()?
            .json::<Vec<TickerResponse>>()
            .await?;

        let quotes = tickers
            .into_iter()
            .map(Quote::try_from)
            .collect::<Result<Vec<Quote>, FetchError>>()?;

        Ok(quotes)
    }
}

fn normalize_symbols(symbols: &[&str]) -> Vec<String> {
    symbols
        .iter()
        .map(|s| format!("\"{}USDT\"", s.to_uppercase()))
        .collect()
}
