pub mod app;
pub mod event;
pub mod ui;
pub mod git;

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{DefaultTerminal, crossterm::event::read};

use crate::app::{App, Mode, Screen};
use crate::event::EventHandler;

fn main() -> Result<()> {
    let mut ap = App::new();
    let event_handler = EventHandler::new(250);

    ratatui::run(|terminal| app(terminal, &mut ap, event_handler))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, app: &mut App, event_handler: EventHandler) -> Result<()> {
    while !app.is_quit {
        terminal.draw(|frame| ui::render(frame, app))?;
        match event_handler.next()? {
           Event::Key(e) => {
               match app.mode {
                   Mode::Command => {
                       match e.code {
                           KeyCode::Esc => {
                               app.mode = app::Mode::Normal;
                               app.input_command.clear();
                           },
                           KeyCode::Backspace => {
                               app.input_command.pop();
                           },
                           KeyCode::Char(v) => app.input_command.push(v),
                           _ => {}
                       }
                   },
                   Mode::Normal => {
                       match e.code {
                           KeyCode::Char('q') => app.is_quit = true,
                           KeyCode::Char('1') => app.screen = Screen::Log,
                           KeyCode::Char('2') => app.screen = Screen::File,
                           KeyCode::Char('3') => app.screen = Screen::Branch,
                           KeyCode::Char(':') => app.mode = app::Mode::Command,
                           KeyCode::Esc => app.mode = app::Mode::Normal,
                           _ => {}
                       }
                   },
               }
           },
           _ => {},
        }
    }
    Ok(())
}
