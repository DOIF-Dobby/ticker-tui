use ratatui::crossterm::event;
use ratatui::crossterm::event::Event;
use ratatui::widgets::{Block, Paragraph};
use std::time::Duration;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let (tx, mut rx) = mpsc::channel::<u64>(10);

    // 보내는 작업: 1초마다 숫자 하나
    tokio::spawn(async move {
        let mut n = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            n += 1;
            if tx.send(n).await.is_err() {
                break; // 받는 쪽이 사라졌으면 그만
            }
        }
    });

    // 화면 반복문: 스레드를 붙잡는 코드라서 spawn_blocking으로
    tokio::task::spawn_blocking(move || {
        ratatui::run(|terminal| {
            let mut latest = 0;
            loop {
                // 채널에 와 있는 값이 있으면 꺼내기 (없으면 기다리지 않고 넘어감)
                while let Ok(n) = rx.try_recv() {
                    latest = n;
                }

                terminal.draw(|frame| {
                    let text = Paragraph::new(format!("받은 값: {latest}"))
                        .block(Block::bordered().title("ticker-tui"));
                    frame.render_widget(text, frame.area());
                })?;

                if event::poll(Duration::from_millis(250))?
                    && let Event::Key(key) = event::read()?
                    && key.code == event::KeyCode::Char('q')
                {
                    break Ok(());
                }
            }
        })
    })
    .await?
}
