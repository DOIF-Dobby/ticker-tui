use crate::cli::{Cli, Exchange};
use crate::source::QuoteSource;
use crate::source::binance::Binance;
use crate::source::upbit::Upbit;
use anyhow::Context;
use clap::Parser;

mod cli;
mod quote;
mod source;

const DEFAULT_SYMBOLS: [&str; 3] = ["BTC", "ETH", "XRP"];

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let search_symbols = if cli.names.is_empty() {
        DEFAULT_SYMBOLS.to_vec()
    } else {
        cli.names.iter().map(|x| x.as_str()).collect()
    };

    let mut quotes = match cli.exchange {
        Exchange::Upbit => Upbit.fetch_quotes(&search_symbols).await,
        Exchange::Binance => Binance.fetch_quotes(&search_symbols).await,
    }
    .context("Failed to fetch quotes")?;

    if let Some(sort_type) = cli.sort {
        sort_type.sort(&mut quotes);
    }
    if cli.reverse {
        quotes.reverse();
    }

    for quote in quotes {
        quote.print();
    }

    Ok(())
}
