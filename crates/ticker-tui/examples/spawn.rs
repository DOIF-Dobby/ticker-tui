use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let name = Arc::new(String::from("업비트"));
    let task_name = Arc::clone(&name);

    println!("같은 곳? {}", Arc::ptr_eq(&name, &task_name)); // spawn 전에
    println!("주인 수: {}", Arc::strong_count(&name));

    let handle = tokio::spawn(async move {
        println!("{task_name} 작업 시작");
        tokio::time::sleep(Duration::from_secs(1)).await;
        println!("작업 끝");
        42
    });

    println!("{name} spawn 했음");

    tokio::time::sleep(Duration::from_millis(500)).await;
    let result = handle.await;

    println!("주인 수: {}", Arc::strong_count(&name));

    println!("{:?}", result);
    println!("main 끝");
}
