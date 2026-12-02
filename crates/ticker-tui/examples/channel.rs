use std::time::Duration;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // 통로 만들기, 10은 통로에 쌓아 둘 수 있는 최대 개수
    let (tx, mut rx) = mpsc::channel::<String>(10);
    let tx2 = tx.clone();

    tokio::spawn(async move {
        for i in 1..=3 {
            tokio::time::sleep(Duration::from_millis(500)).await;
            tx.send(format!("시세 {i}번째")).await.unwrap();
        }
        println!("보내는 쪽 끝");
    });

    drop(tx2);

    // 받는 쪽: 하나씩 꺼내서 출력
    while let Some(msg) = rx.recv().await {
        println!("받음: {msg}");
    }
    println!("받는 쪽 끝");
}
