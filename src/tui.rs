use crate::cli::SortType;
use crate::quote::Quote;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Constraint;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Row, Table};
use std::time::Duration;
use tokio::sync::mpsc;

pub enum Message {
    Quotes(Vec<Quote>),
    Error(String),
}

pub fn run(mut rx: mpsc::Receiver<Message>, mut sort: Option<SortType>) -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut latest = Vec::<Quote>::new();
        let mut error: Option<String> = None;

        loop {
            while let Ok(message) = rx.try_recv() {
                match message {
                    Message::Quotes(quotes) => {
                        latest = quotes;
                        error = None;
                    }
                    Message::Error(e) => {
                        error = Some(e);
                    }
                }
            }

            if let Some(sort_type) = &sort {
                sort_type.sort(&mut latest);
            }

            terminal.draw(|frame| {
                let rows = latest.iter().map(|quote| {
                    let color = match quote.fluctuation_rate {
                        r if r > 0.0 => Color::Red,
                        r if r < 0.0 => Color::Blue,
                        _ => Color::Reset,
                    };

                    Row::new(vec![
                        quote.name.clone(),
                        format!("{:.2}", quote.price),
                        format!("{:+.2}%", quote.fluctuation_rate),
                    ])
                    .style(Style::new().fg(color))
                });

                let mut block = Block::bordered().title("ticker-tui");
                if let Some(e) = &error {
                    block = block.title_bottom(e.as_str());
                }

                let table = Table::new(
                    rows,
                    [
                        Constraint::Length(12),
                        Constraint::Length(14),
                        Constraint::Length(10),
                    ],
                )
                .header(Row::new(vec!["종목", "가격", "변동률"]))
                .block(block);

                frame.render_widget(table, frame.area());
            })?;

            if event::poll(Duration::from_millis(250))?
                && let Event::Key(key) = event::read()?
            {
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Char('c') => sort = Some(SortType::Change),
                    KeyCode::Char('n') => sort = Some(SortType::Name),
                    _ => {}
                }
            }
        }
    })
}
