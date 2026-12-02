use crate::cli::{Cli, Exchange};
use crate::quote::Quote;
use crate::source::binance::Binance;
use crate::source::upbit::Upbit;
use crate::source::{FetchError, QuoteSource};
use crate::tui::Message;
use anyhow::Context;
use clap::Parser;
use std::time::Duration;

mod cli;
mod quote;
mod source;
mod tui;

const DEFAULT_SYMBOLS: [&str; 3] = ["BTC", "ETH", "XRP"];

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if cli.tui {
        let secs = cli.watch.unwrap_or(3);
        let (tx, rx) = tokio::sync::mpsc::channel::<Message>(10);

        let sort = cli.sort.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(secs));
            let search_symbols = symbols(&cli);
            loop {
                interval.tick().await;

                match get_quotes(&cli, &search_symbols).await {
                    Ok(quotes) => {
                        if tx.send(Message::Quotes(quotes)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let unknown = matches!(
                            e.downcast_ref::<FetchError>(),
                            Some(FetchError::UnknownSymbol(_))
                        );

                        if tx.send(Message::Error(format!("{e:#}"))).await.is_err() {
                            break;
                        }

                        if unknown {
                            break;
                        }
                    }
                };
            }
        });

        tokio::task::spawn_blocking(move || tui::run(rx, sort)).await??;
        return Ok(());
    }

    let search_symbols = symbols(&cli);

    match cli.watch {
        Some(secs) => {
            let mut interval = tokio::time::interval(Duration::from_secs(secs));

            loop {
                interval.tick().await;
                print_quotes(&cli, &search_symbols).await?;
                println!("----------------------------");
            }
        }
        None => {
            print_quotes(&cli, &search_symbols).await?;
            Ok(())
        }
    }
}

fn symbols(cli: &Cli) -> Vec<&str> {
    if cli.names.is_empty() {
        DEFAULT_SYMBOLS.to_vec()
    } else {
        cli.names.iter().map(|x| x.as_str()).collect()
    }
}

async fn print_quotes(cli: &Cli, search_symbols: &[&str]) -> anyhow::Result<()> {
    let quotes = get_quotes(cli, search_symbols).await?;
    for quote in quotes {
        println!("{quote}");
    }

    Ok(())
}

async fn get_quotes(cli: &Cli, search_symbols: &[&str]) -> anyhow::Result<Vec<Quote>> {
    let mut quotes = match cli.exchange {
        Exchange::Upbit => Upbit.fetch_quotes(search_symbols).await,
        Exchange::Binance => Binance.fetch_quotes(search_symbols).await,
        Exchange::All => {
            let (upbit_result, binance_result) = tokio::join!(
                Upbit.fetch_quotes(search_symbols),
                Binance.fetch_quotes(search_symbols)
            );

            let mut upbit_quotes = upbit_result.context("Failed to fetch quotes from Upbit")?;
            let binance_quotes = binance_result.context("Failed to fetch quotes from Binance")?;

            upbit_quotes.extend(binance_quotes);

            Ok(upbit_quotes)
        }
    }
    .context("Failed to fetch quotes")?;

    if let Some(sort_type) = &cli.sort {
        sort_type.sort(&mut quotes);
    }
    if cli.reverse {
        quotes.reverse();
    }

    Ok(quotes)
}
