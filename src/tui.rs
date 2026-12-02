use crate::quote::Quote;
use ratatui::crossterm::event;
use ratatui::crossterm::event::Event;
use ratatui::widgets::{Block, Paragraph};
use std::time::Duration;
use tokio::sync::mpsc;

pub fn run(mut rx: mpsc::Receiver<Vec<Quote>>) -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut latest = Vec::<Quote>::new();
        loop {
            while let Ok(quotes) = rx.try_recv() {
                latest = quotes;
            }

            let price_text = latest
                .iter()
                .map(|quote| quote.to_string())
                .collect::<Vec<_>>()
                .join("\n");

            terminal.draw(|frame| {
                let text = Paragraph::new(format!("{price_text}"))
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
}
