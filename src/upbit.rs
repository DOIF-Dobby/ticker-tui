use crate::quote::Quote;
use anyhow::Context;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct TickerResponse {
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
            base_currency.to_string(),
            value.trade_price,
            value.signed_change_rate * 100.0,
        )
    }
}

pub fn fetch_quotes() -> anyhow::Result<Vec<Quote>> {
    let response =
        reqwest::blocking::get("https://api.upbit.com/v1/ticker?markets=KRW-BTC,KRW-ETH")
            .context("요청 실패")?
            .error_for_status()
            .context("응답 status 오류")?
            .json::<Vec<TickerResponse>>()
            .context("Json 파싱 실패")?;

    let quotes = response.into_iter().map(Quote::from).collect();

    Ok(quotes)
}
