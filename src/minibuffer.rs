use MiniBufferEvent::{ProccesedInput, Unfocus};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, text::Line, widgets::Widget};

use crate::cell_map::MapMessage;

pub enum MiniBufferEvent {
    Unfocus,
    ProccesedInput(MapMessage),
}

pub struct MiniBuffer {
    pub text: String,
    color: Color,
}

fn send_message_to_map(cmd: &str) -> MapMessage {
    let command = cmd.trim_start_matches(':').trim();
    match command.split(' ').collect::<Vec<&str>>()[..] {
        ["w", filename] => MapMessage::Save(filename.to_string()),
        ["e", filename] => MapMessage::Load(filename.to_string()),
        ["q"] => MapMessage::Quit,
        _ => MapMessage::Error {
            msg: format!("Unknown command: {cmd}"),
        },
    }
}

impl MiniBuffer {
    pub const fn new() -> Self {
        Self {
            text: String::new(),
            color: Color::White,
        }
    }

    pub fn on_enter(&mut self) {
        self.color = Color::White;
        self.text.clear();
        self.set_text(":".to_string(), Color::White);
    }

    pub fn set_text(&mut self, text: String, color: Color) {
        self.text = text;
        self.color = color;
    }

    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<MiniBufferEvent> {
        match key_event.code {
            KeyCode::Esc => {
                self.text.clear();
                Some(Unfocus)
            }
            KeyCode::Backspace => {
                let _ = self.text.pop();
                None
            }
            KeyCode::Char(c) => {
                self.text.push(c);
                None
            }
            KeyCode::Enter => Some(ProccesedInput(send_message_to_map(&self.text))),
            _ => None,
        }
    }
}

impl Widget for &MiniBuffer {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let message = Line::from(self.text.clone()).style(self.color);
        message.render(area, buf);
    }
}
