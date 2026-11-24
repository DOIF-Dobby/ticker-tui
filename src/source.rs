use crate::quote::Quote;

pub mod binance;
pub mod upbit;

pub trait QuoteSource {
    fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>>;
}
