mod cell_map;
mod color_serde;
mod minibuffer;

use std::io;

use color_eyre::eyre::Result;

use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Color,
};

use crate::{
    cell_map::{CellMap, MapEvent, Mode},
    minibuffer::{MiniBuffer, MiniBufferEvent},
};

enum Focus {
    Map,
    MiniBuffer,
}

struct App {
    exit: bool,
    cell_map: CellMap,
    minibuffer: MiniBuffer,
    focus: Focus,
}

impl App {
    fn build(filename: Option<String>) -> Self {
        let mut app = Self {
            exit: false,
            cell_map: CellMap::build(),
            minibuffer: MiniBuffer::new(),
            focus: Focus::Map,
        };

        if let Some(f) = filename {
            match app.cell_map.load_map(f) {
                Ok(()) => app
                    .minibuffer
                    .set_text("Map loaded correctly :3".to_string(), Color::Green),
                Err(err) => app.minibuffer.set_text(err.to_string(), Color::Red),
            }
        }

        app
    }
    /// # Errors
    ///
    /// It will return an error if it fails to read the terminal's size
    /// or if it cant draw itself in the buffer
    /// or if can't read events from crossterm
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
            self.cell_map.update();
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let layout = Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints(vec![Constraint::Fill(1), Constraint::Length(1)])
            .split(frame.area());

        self.cell_map.set_visible(layout[0]);

        frame.render_widget(&self.cell_map, layout[0]);
        frame.render_widget(&self.minibuffer, layout[1]);
    }

    fn handle_minibuffer_events(&mut self, ev: MiniBufferEvent) {
        match ev {
            MiniBufferEvent::Unfocus => {
                self.cell_map.set_mode(cell_map::State::Normal);
                self.focus = Focus::Map;
            }
            MiniBufferEvent::RawInput(cmd) => {
                self.cell_map.set_mode(cell_map::State::Normal);
                self.focus = Focus::Map;
                let ev = self.cell_map.handle_command(&cmd);
                self.handle_map_event(&ev);
            }
        }
    }

    fn handle_map_event(&mut self, ev: &MapEvent) {
        match ev {
            MapEvent::Quit => self.exit = true,
            MapEvent::RequestInput => {
                self.cell_map
                    .set_mode(cell_map::State::Active(Mode::Prompt));
                self.minibuffer.on_enter();
                self.focus = Focus::MiniBuffer;
            }
            MapEvent::StatusMessage(msg, clr) => {
                self.minibuffer.set_text(msg.clone(), *clr);
            }
        }
    }

    fn handle_focus(&mut self, key_event: KeyEvent) {
        match self.focus {
            Focus::Map => {
                if let Some(ev) = self.cell_map.handle_events(key_event) {
                    self.handle_map_event(&ev);
                }
            }
            Focus::MiniBuffer => {
                if let Some(ev) = self.minibuffer.handle_events(key_event) {
                    self.handle_minibuffer_events(ev);
                }
            }
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_focus(key_event);
            }
            _ => {}
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let filename = std::env::args().nth(1);
    let mut app = App::build(filename);
    Ok(ratatui::run(|terminal| app.run(terminal))?)
}
