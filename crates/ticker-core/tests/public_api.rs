use rust_decimal::Decimal;
use std::sync::Arc;
use ticker_core::{FetchError, Quote, QuoteSource};

struct FakeSource;

impl QuoteSource for FakeSource {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
        let result = symbols
            .iter()
            .map(|symbol| Quote::new(symbol.to_string(), Decimal::ZERO, Decimal::ZERO))
            .collect();

        Ok(result)
    }
}

async fn fetch_in_background<S>(source: Arc<S>) -> Result<Vec<Quote>, FetchError>
where
    S: QuoteSource + Send + Sync + 'static,
{
    tokio::spawn(async move { source.fetch_quotes(&["BTC", "ETH"]).await })
        .await
        .unwrap()
}

#[tokio::test]
async fn external_source_can_be_spawned() {
    let quotes = fetch_in_background(Arc::new(FakeSource)).await.unwrap();
    let names: Vec<&str> = quotes.iter().map(|q| q.name.as_str()).collect();
    assert_eq!(names, vec!["BTC", "ETH"]);
}
