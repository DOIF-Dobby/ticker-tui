//! 업비트, 바이낸스 시세를 조회하는 라이브러리.

mod quote;
mod source;

pub use quote::Quote;
pub use source::binance::Binance;
pub use source::upbit::{Upbit, UpbitTicker};
pub use source::{FetchError, QuoteSource};
