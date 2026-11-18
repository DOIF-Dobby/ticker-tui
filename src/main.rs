use crate::cli::Cli;
use crate::quote::Quote;
use clap::Parser;

mod cli;
mod quote;

fn main() {
    let quote1 = Quote::new("BTC/KRW".to_string(), "BTC".to_string(), 145000000.0, -1.25);
    let quote2 = Quote::new("ETH/KRW".to_string(), "ETH".to_string(), 5200000.0, 5.05);

    let quotes = vec![quote1, quote2];

    let cli = Cli::parse();

    let mut matched_quotes = find_quote(&quotes, &cli.names);

    if let Some(sort_type) = cli.sort {
        sort_type.sort(&mut matched_quotes);
    }
    if cli.reverse {
        matched_quotes.reverse();
    }

    for quote in matched_quotes {
        quote.print();
    }
}

fn find_quote<'a>(quotes: &'a [Quote], names: &[String]) -> Vec<&'a Quote> {
    if names.is_empty() {
        return quotes.iter().collect();
    }

    names
        .iter()
        .filter_map(|name| {
            quotes
                .iter()
                .find(|quote| &quote.short_name == name)
                .or_else(|| {
                    eprintln!("{name}: 지원하지 않는 심볼입니다.");
                    None
                })
        })
        .collect()
}
