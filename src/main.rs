use crate::cli::Cli;
use crate::quote::Quote;
use crate::upbit::fetch_quotes;
use anyhow::Context;
use clap::Parser;

mod cli;
mod quote;
mod upbit;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let quotes = fetch_quotes().context("Failed to fetch quotes")?;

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

    Ok(())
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
