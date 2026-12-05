mod cell_map;
mod color_serde;
mod minibuffer;

use std::io;

use color_eyre::eyre::Result;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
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
                self.cell_map.set_state(cell_map::State::Normal);
                self.focus = Focus::Map;
            }
            MiniBufferEvent::ProccesedInput(msg) => {
                self.cell_map.set_state(cell_map::State::Normal);
                self.focus = Focus::Map;
                let ev = self.cell_map.handle_message(msg);
                self.handle_map_event(&ev);
            }
        }
    }

    fn handle_map_event(&mut self, ev: &MapEvent) {
        match ev {
            MapEvent::Quit => self.exit = true,
            MapEvent::StatusMessage(msg, color) => {
                self.minibuffer.set_text(msg.clone(), *color);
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

    fn set_minubuffer_focus(&mut self) {
        self.cell_map
            .set_state(cell_map::State::Active(Mode::Prompt));
        self.minibuffer.on_enter();
        self.focus = Focus::MiniBuffer;
    }

    // we use this one to force cell_map to save
    fn global_save(&mut self) {
        if let Some(ref filename) = self.cell_map.get_filename() {
            match self.cell_map.save_map(filename.clone()) {
                Ok(_) => self
                    .minibuffer
                    .set_text("Map loaded correctly :3".to_string(), Color::Green),
                Err(err) => self.minibuffer.set_text(err.to_string(), Color::Red),
            }
        } else {
            self.minibuffer
                .set_text("No file has been set!".to_string(), Color::Red);
        }
    }

    fn handle_global_keys(&mut self, key_event: KeyEvent) {
        if self.cell_map.get_state() != cell_map::State::Normal {
            return;
        }

        match key_event.code {
            KeyCode::Char('q') => self.exit = true,
            KeyCode::Char(':') => self.set_minubuffer_focus(),
            KeyCode::Char('s') => self.global_save(),
            _ => panic!("That is NOT a global key"),
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('q' | ':' | 's') => self.handle_global_keys(key_event),
                    _ => self.handle_focus(key_event),
                }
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
