use crate::quote::Quote;
use crate::source::QuoteSource;
use anyhow::Context;
use serde::Deserialize;

pub struct Upbit;

#[derive(Deserialize, Debug)]
struct TickerResponse {
    market: String,
    trade_price: f64,
    signed_change_rate: f64,
}

impl From<TickerResponse> for Quote {
    fn from(value: TickerResponse) -> Self {
        let (quote_currency, base_currency) = value
            .market
            .split_once("-")
            .expect("업비트 market은 KRW-XXX 형식");

        Quote::new(
            format!("{}/{}", base_currency, quote_currency),
            value.trade_price,
            value.signed_change_rate * 100.0,
        )
    }
}

impl QuoteSource for Upbit {
    async fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>> {
        let markets = normalize_symbols(symbols).join(",");

        let response = reqwest::get(format!(
            "https://api.upbit.com/v1/ticker?markets={}",
            markets
        ))
        .await
        .context("요청 실패")?
        .error_for_status()
        .context("응답 status 오류")?
        .json::<Vec<TickerResponse>>()
        .await
        .context("Json 파싱 실패")?;

        let quotes = response.into_iter().map(Quote::from).collect();

        Ok(quotes)
    }
}

fn normalize_symbols(symbols: &[&str]) -> Vec<String> {
    symbols
        .iter()
        .map(|symbol| format!("KRW-{}", symbol.to_uppercase()))
        .collect()
}
