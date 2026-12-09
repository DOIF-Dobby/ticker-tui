use crate::cli::SortType;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Constraint;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Row, Table};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::time::Duration;
use ticker_core::Quote;
use tokio::sync::mpsc;

pub enum Message {
    Quotes(Vec<Quote>),
    Quote(Quote),
    Error(String),
}

pub fn run(mut rx: mpsc::Receiver<Message>, mut sort: Option<SortType>) -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut latest = HashMap::<String, Quote>::new();
        let mut error: Option<String> = None;
        let mut list = Vec::<Quote>::new();

        loop {
            while let Ok(message) = rx.try_recv() {
                match message {
                    Message::Quotes(quotes) => {
                        for quote in quotes {
                            latest.insert(quote.name.clone(), quote);
                        }

                        error = None;
                    }
                    Message::Quote(quote) => {
                        latest.insert(quote.name.clone(), quote);
                        error = None;
                    }
                    Message::Error(e) => {
                        error = Some(e);
                    }
                }

                list = latest.values().cloned().collect();
            }

            if let Some(sort_type) = &sort {
                sort_type.sort(&mut list);
            }

            terminal.draw(|frame| {
                let rows = list.iter().map(|quote| {
                    let color = match quote.fluctuation_rate {
                        r if r > Decimal::ZERO => Color::Red,
                        r if r < Decimal::ZERO => Color::Blue,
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
