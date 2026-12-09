use crate::quote::Quote;
use crate::source::{FetchError, QuoteSource};
use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::Deserialize;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

pub struct Upbit;

pub struct UpbitTicker {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Upbit {
    pub async fn subscribe(&self, symbols: &[&str]) -> Result<UpbitTicker, FetchError> {
        let (mut ws, _) = connect_async("wss://api.upbit.com/websocket/v1").await?;

        let codes = normalize_symbols(symbols);

        let request = serde_json::json!([
            {"ticket": "ticker-tui"},
            {"type": "ticker", "codes": codes}
        ]);
        ws.send(Message::text(request.to_string())).await?;

        Ok(UpbitTicker { ws })
    }
}

impl UpbitTicker {
    pub async fn next(&mut self) -> Option<Result<Quote, FetchError>> {
        loop {
            let message = self.ws.next().await?;
            match message {
                Ok(Message::Binary(bytes)) => {
                    let result = serde_json::from_slice::<TickerResponse>(&bytes)
                        .map(Quote::from)
                        .map_err(FetchError::Invalid);

                    return Some(result);
                }
                Ok(_) => {}
                Err(e) => {
                    return Some(Err(FetchError::from(e)));
                }
            }
        }
    }
}

#[derive(Deserialize, Debug)]
struct TickerResponse {
    #[serde(alias = "code")]
    market: String,
    trade_price: Decimal,
    signed_change_rate: Decimal,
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
            (value.signed_change_rate * Decimal::ONE_HUNDRED).normalize(),
        )
    }
}

impl QuoteSource for Upbit {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
        let markets = normalize_symbols(symbols).join(",");

        let response = reqwest::get(format!(
            "https://api.upbit.com/v1/ticker?markets={}",
            markets
        ))
        .await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(FetchError::UnknownSymbol(markets));
        }

        let tickers = response
            .error_for_status()?
            .json::<Vec<TickerResponse>>()
            .await?;

        let quotes = tickers.into_iter().map(Quote::from).collect();

        Ok(quotes)
    }
}

fn normalize_symbols(symbols: &[&str]) -> Vec<String> {
    symbols
        .iter()
        .map(|symbol| format!("KRW-{}", symbol.to_uppercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_symbols_adds_krw_prefix_and_uppercase() {
        let result = normalize_symbols(&["btc", "Eth"]);
        assert_eq!(result, vec!["KRW-BTC", "KRW-ETH"]);
    }

    #[test]
    fn parse_websocket_ticker() {
        let json = r#"{"type":"ticker","code":"KRW-BTC","trade_price":64540000.0,"signed_change_rate":0.0162}"#;
        let ticker: TickerResponse = serde_json::from_str(json).unwrap();
        let quote = Quote::from(ticker);

        assert_eq!(quote.name, "BTC/KRW");
    }
}
