use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    let start = Instant::now();

    // 2초 걸림
    // let a = fetch("업비트", 2).await;
    // 1초 걸림
    // let b = fetch("바이낸스", 1).await;

    // 2초 걸릴듯
    let (a, b) = tokio::join!(fetch("업비트", 2), fetch("바이낸스", 1));

    // f를 만들었음이 먼저 출력됨
    let f = fetch("코인원", 1);
    println!("f를 만들었음");

    let c = f.await;

    // 이건 불가하다. f.await 하면 main 스코프에서 f에 대한 소유권이 넘어가므로
    // let c2 = f.await;
    println!("{c}");

    println!("{a}, {b}");
    // 걸린시간 3초
    println!("걸린 시간: {:?}", start.elapsed());
}

async fn fetch(name: &str, secs: u64) -> String {
    println!("{name} 시작");
    tokio::time::sleep(Duration::from_secs(secs)).await;
    println!("{name} 끝");
    format!("{name} 결과")
}
