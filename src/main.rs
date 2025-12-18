// ANCHOR: imports
use std::{fs, io, path::PathBuf};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, List, ListItem, Paragraph, Widget},
};
// ANCHOR_END: imports

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let app_result = App::default().run(&mut terminal);
    ratatui::restore();
    app_result
}

// ANCHOR: app
#[derive(Debug)]
pub struct App {
    counter: u8,
    exit: bool,
    files: Vec<PathBuf>,
    selected: usize,
}
// ANCHOR_END: app

impl Default for App {
    fn default() -> Self {
        let documents = dirs::document_dir().expect("not found directory");

        let files = fs::read_dir(documents)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).collect())
            .unwrap_or_default();

        Self {
            counter: 0,
            exit: false,
            files,
            selected: 0,
        }
    }
}

// ANCHOR: impl App
impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)])
                .areas(frame.area());

        self.draw_file_explorer(frame, left);
        frame.render_widget(self, right);
    }

    fn draw_file_explorer(&self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .files
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");

                let style = if i == self.selected {
                    Style::new()
                        .bg(Color::Rgb(88, 91, 112))
                        .fg(Color::Rgb(186, 194, 222))
                } else {
                    Style::new().fg(Color::Rgb(186, 194, 222))
                };

                ListItem::new(name).style(style)
            })
            .collect();

        let list = List::new(items).block(
            Block::bordered()
                .title(" Documents ")
                .bold()
                .border_style(Style::new().fg(Color::Rgb(205, 214, 244)))
                .border_set(border::THICK),
        );

        frame.render_widget(list, area);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),

            KeyCode::Up => {
                if self.selected > 0 {
                    return self.selected -= 1;
                }

                self.selected = self.files.len() - 1;
            }

            KeyCode::Down => {
                if self.selected + 1 < self.files.len() {
                    return self.selected += 1;
                }

                self.selected = 0;
            }

            KeyCode::Left => self.decrement_counter(),
            KeyCode::Right => self.increment_counter(),

            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_counter(&mut self) {
        self.counter = self.counter.saturating_add(1);
    }

    fn decrement_counter(&mut self) {
        self.counter = self.counter.saturating_sub(1);
    }
}
// ANCHOR_END: impl App

// ANCHOR: impl Widget
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Decrement ".blue().into(),
            "<Left>".blue().bold(),
            " Increment ".blue().into(),
            "<Right>".blue().bold(),
            " Quit ".blue().into(),
            "<Q> ".blue().bold(),
        ]);

        let block = Block::bordered()
            .title(title.left_aligned())
            .title_bottom(instructions.centered())
            .border_style(Style::new().fg(Color::Rgb(205, 214, 244)))
            .border_set(border::THICK);

        let selected_file = self
            .files
            .get(self.selected)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("—");

        let counter_text = Text::from(vec![Line::from(vec![
            "File: ".blue().into(),
            selected_file.cyan().bold(),
            " - ".cyan().into(),
            self.counter.to_string().cyan().into(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}
// ANCHOR_END: impl Widget
