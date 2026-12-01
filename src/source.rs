use crate::quote::Quote;

pub mod binance;
pub mod upbit;

pub trait QuoteSource {
    async fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>>;
}
