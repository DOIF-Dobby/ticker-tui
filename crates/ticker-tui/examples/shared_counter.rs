use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let start = std::time::Instant::now();

    let count = Arc::new(Mutex::new(String::new()));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let count = Arc::clone(&count);
        handles.push(tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;

            count.lock().unwrap().push('a');
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!("count = {}", count.lock().unwrap());
    println!("걸린 시간: {:?}", start.elapsed());
}
