use clap::{Parser, ValueEnum};
use ticker_core::Quote;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// 조회할 종목 (예: BTC ETH). 생략하면 BTC, ETH, XRP
    pub names: Vec<String>,
    /// 정렬 순서
    #[arg(short, long)]
    pub sort: Option<SortType>,
    /// 역순으로 정렬합니다. sort 옵션 필수
    #[arg(short, long, requires = "sort")]
    pub reverse: bool,
    /// 거래소를 선택합니다. 기본값은 Upbit입니다.
    #[arg(short, long, value_enum, default_value_t = Exchange::Upbit)]
    pub exchange: Exchange,
    /// N초마다 시세를 갱신합니다
    #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..))]
    pub watch: Option<u64>,
    /// TUI 화면으로 시세를 봅니다
    #[arg(short, long)]
    pub tui: bool,
}

#[derive(Clone, ValueEnum)]
pub enum SortType {
    Change,
    Name,
}

#[derive(Clone, ValueEnum)]
pub enum Exchange {
    Upbit,
    Binance,
    All,
}

impl SortType {
    pub fn sort(&self, quotes: &mut [Quote]) {
        quotes.sort_by(|quote1, quote2| match self {
            SortType::Change => quote2.fluctuation_rate.cmp(&quote1.fluctuation_rate),
            SortType::Name => quote1.name.cmp(&quote2.name),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    fn quote(name: &str, rate: Decimal) -> Quote {
        Quote::new(name.to_string(), Decimal::ZERO, rate)
    }

    fn names(quotes: &[Quote]) -> Vec<&str> {
        quotes.iter().map(|q| q.name.as_str()).collect()
    }

    #[test]
    fn sort_change() {
        let mut quotes = vec![
            quote("XRP/KRW", dec!(0.01)),
            quote("BTC/KRW", dec!(1.23)),
            quote("ETH/KRW", dec!(0.5)),
        ];
        SortType::Change.sort(&mut quotes);
        assert_eq!(names(&quotes), vec!["BTC/KRW", "ETH/KRW", "XRP/KRW"]);
    }

    #[test]
    fn sort_name() {
        let mut quotes = vec![
            quote("XRP/KRW", dec!(-0.01)),
            quote("BTC/KRW", dec!(1.23)),
            quote("ETH/KRW", Decimal::ZERO),
        ];
        SortType::Name.sort(&mut quotes);
        assert_eq!(names(&quotes), vec!["BTC/KRW", "ETH/KRW", "XRP/KRW"]);
    }
}
