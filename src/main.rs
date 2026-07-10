pub mod app;
pub mod event;
pub mod git;
pub mod ui;
pub mod update;

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{DefaultTerminal, crossterm::event::read};

use crate::app::{App, Mode, Screen};
use crate::event::EventHandler;
use crate::update::update;

fn main() -> Result<()> {
    // TODO: gitディレクトリなのか確認
    let mut ap = App::new()?;
    let event_handler = EventHandler::new(250);

    ratatui::run(|terminal| app(terminal, &mut ap, event_handler))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, app: &mut App, event_handler: EventHandler) -> Result<()> {
    while !app.is_quit {
        terminal.draw(|frame| ui::render(frame, app))?;
        let _ = update(app, &event_handler);
    }
    Ok(())
}
