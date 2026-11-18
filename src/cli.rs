use crate::quote::Quote;
use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    pub names: Vec<String>,
    #[arg(short, long)]
    pub sort: Option<SortType>,
    /// 역순으로 정렬합니다. sort 옵션 필수
    #[arg(short, long, requires = "sort")]
    pub reverse: bool,
}

#[derive(Clone, ValueEnum)]
pub enum SortType {
    Change,
    Name,
}

impl SortType {
    pub fn sort(&self, quotes: &mut [&Quote]) {
        quotes.sort_by(|quote1, quote2| match self {
            SortType::Change => quote2.fluctuation_rate.total_cmp(&quote1.fluctuation_rate),
            SortType::Name => quote1.name.cmp(&quote2.name),
        });
    }
}
