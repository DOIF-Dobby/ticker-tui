use crate::quote::Quote;
use crate::source::QuoteSource;
use anyhow::{Context, Error};
use serde::Deserialize;

pub struct Binance;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct TickerResponse {
    symbol: String,
    last_price: String,
    price_change_percent: String,
}

impl TryFrom<TickerResponse> for Quote {
    type Error = anyhow::Error;

    fn try_from(value: TickerResponse) -> Result<Self, Self::Error> {
        let symbol = value
            .symbol
            .strip_suffix("USDT")
            .context("Binance는 USDT로 끝나는 심볼만 지원합니다.")?;

        let quote = Quote::new(
            format!("{}/USDT", symbol),
            value.last_price.parse().context("가격 파싱 실패")?,
            value
                .price_change_percent
                .parse()
                .context("변화율 파싱 실패")?,
        );

        Ok(quote)
    }
}

impl QuoteSource for Binance {
    async fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>> {
        let symbols = normalize_symbols(symbols).join(",");

        let response = reqwest::get(format!(
            "https://api.binance.com/api/v3/ticker/24hr?symbols=[{}]",
            symbols
        ))
        .await
        .context("요청 실패")?
        .error_for_status()
        .context("응답 status 오류")?
        .json::<Vec<TickerResponse>>()
        .await
        .context("Json 파싱 실패")?;

        let quotes = response
            .into_iter()
            .map(Quote::try_from)
            .collect::<Result<Vec<Quote>, Error>>()
            .context("바이낸스 응답을 시세로 변환 실패")?;

        Ok(quotes)
    }
}

fn normalize_symbols(symbols: &[&str]) -> Vec<String> {
    symbols
        .iter()
        .map(|s| format!("\"{}USDT\"", s.to_uppercase()))
        .collect()
}
