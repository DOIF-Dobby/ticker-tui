use crate::cli::{Cli, Exchange};
use crate::tui::Message;
use anyhow::Context;
use clap::Parser;
use std::time::Duration;
use ticker_core::Binance;
use ticker_core::Quote;
use ticker_core::Upbit;
use ticker_core::{FetchError, QuoteSource};

mod cli;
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
            let search_symbols = symbols(&cli);

            if matches!(cli.exchange, Exchange::Upbit) {
                let mut ticker = match Upbit.subscribe(&search_symbols).await {
                    Ok(value) => value,
                    Err(e) => {
                        let _ = tx
                            .send(Message::Error(format!("{:#}", anyhow::Error::from(e))))
                            .await;
                        return;
                    }
                };

                while let Some(result) = ticker.next().await {
                    let message = match result {
                        Ok(quote) => Message::Quote(quote),
                        Err(e) => Message::Error(format!("{:#}", anyhow::Error::from(e))),
                    };

                    if tx.send(message).await.is_err() {
                        return;
                    }
                }

                let _ = tx
                    .send(Message::Error("연결이 종료되었습니다".to_string()))
                    .await;
                return;
            }

            let mut interval = tokio::time::interval(Duration::from_secs(secs));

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
        Exchange::All => fetch_both(&Upbit, &Binance, search_symbols).await,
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

async fn fetch_both<A: QuoteSource, B: QuoteSource>(
    a: &A,
    b: &B,
    symbols: &[&str],
) -> Result<Vec<Quote>, FetchError> {
    let (a_result, b_result) = tokio::join!(a.fetch_quotes(symbols), b.fetch_quotes(symbols));

    let mut a_quotes = a_result?;
    let b_quotes = b_result?;

    a_quotes.extend(b_quotes);

    Ok(a_quotes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    struct FakeSource(&'static str);

    impl QuoteSource for FakeSource {
        async fn fetch_quotes(&self, _symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
            Ok(vec![Quote::new(self.0.to_string(), dec!(1.0), dec!(0.0))])
        }
    }

    struct FailingSource;

    impl QuoteSource for FailingSource {
        async fn fetch_quotes(&self, _symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
            Err(FetchError::UnknownSymbol("FOO".to_string()))
        }
    }

    #[tokio::test]
    async fn fetch_both_combines_a_then_b() {
        let quotes = fetch_both(&FakeSource("A"), &FakeSource("B"), &["X"])
            .await
            .unwrap();
        let names: Vec<&str> = quotes.iter().map(|q| q.name.as_str()).collect();

        assert_eq!(names, vec!["A", "B"]);
    }

    #[tokio::test]
    async fn fetch_fails_contains_failing_source() {
        let result = fetch_both(&FailingSource, &FakeSource("B"), &["X"]).await;

        assert!(matches!(result, Err(FetchError::UnknownSymbol(_))));
    }
}
