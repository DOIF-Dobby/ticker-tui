use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 연결
    let (mut ws, _) = connect_async("wss://api.upbit.com/websocket/v1").await?;

    // 2. 구독 요청 (업비트가 정한 형식)
    let request = r#"[{"ticket":"ticker-tui"},{"type":"ticker","codes":["KRW-BTC","KRW-ETH"]}]"#;
    ws.send(Message::text(request)).await?;

    // 3. 받기: 서버가 보내 줄 때마다 하나씩
    while let Some(message) = ws.next().await {
        let message = message?;
        match message {
            Message::Text(text) => println!("text: {}", text),
            Message::Binary(bytes) => {
                let ticker: Ticker = serde_json::from_slice(&bytes)?;
                println!("{ticker:?}");
            }
            _ => {}
        }
    }

    Ok(())
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct Ticker {
    code: String,
    trade_price: f64,
    signed_change_rate: f64,
}
