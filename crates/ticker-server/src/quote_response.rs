use serde::Serialize;
use ticker_core::Quote;

#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    pub symbol: String,
    pub price: f64,
    pub change_rate: f64,
}

impl From<Quote> for QuoteResponse {
    fn from(value: Quote) -> Self {
        Self {
            symbol: value.name,
            price: value.price,
            change_rate: value.fluctuation_rate,
        }
    }
}
