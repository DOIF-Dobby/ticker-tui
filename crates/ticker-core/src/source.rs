use crate::quote::Quote;

pub mod binance;
pub mod upbit;

pub trait QuoteSource {
    fn fetch_quotes(
        &self,
        symbols: &[&str],
    ) -> impl Future<Output = Result<Vec<Quote>, FetchError>> + Send;
}

#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("가격 파싱 실패")]
    Parse(#[from] std::num::ParseFloatError),

    #[error("지원하지 않는 심볼: {0}")]
    UnsupportedSymbol(String),

    #[error("거래소 요청 실패")]
    Http(#[from] reqwest::Error),

    #[error("없는 종목: {0}")]
    UnknownSymbol(String),

    #[error("웹소켓 통신 실패")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),

    #[error("잘못된 응답")]
    Invalid(#[from] serde_json::error::Error),
}
