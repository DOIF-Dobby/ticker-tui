use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::widgets::{Block, Paragraph};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut count = 0;

        loop {
            count += 1;
            terminal.draw(|frame| {
                let text =
                    Paragraph::new(format!("안녕, ratatui! (q를 누르면 종료)\ncount: {count}"))
                        .block(Block::bordered().title("ticker-tui"));
                frame.render_widget(text, frame.area());
            })?;

            if event::poll(Duration::from_millis(250))?
                && let Event::Key(key) = event::read()?
                && key.code == KeyCode::Char('q')
            {
                break Ok(());
            }
        }
    })
}
