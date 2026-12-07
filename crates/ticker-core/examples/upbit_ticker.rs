use ticker_core::Upbit;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ticker = Upbit.subscribe(&["BTC", "ETH"]).await?;
    while let Some(quote) = ticker.next().await {
        println!("{}", quote?);
    }
    Ok(())
}
