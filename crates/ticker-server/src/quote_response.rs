use rust_decimal::Decimal;
use serde::Serialize;
use ticker_core::Quote;

#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    pub symbol: String,
    pub price: Decimal,
    pub change_rate: Decimal,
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
