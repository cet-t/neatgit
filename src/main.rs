pub mod app;
pub mod event;
pub mod ui;

use color_eyre::Result;
use ratatui::{DefaultTerminal, crossterm::event::read};

use crate::app::App;

fn main() -> Result<()> {
    // TODO: appの初期化
    let mut ap = App::new();

    ratatui::run(|terminal| app(terminal, &mut ap))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.is_quit {
        terminal.draw(|frame| ui::render(frame))?;
        if read()?.is_key_press() {
            app.is_quit = true;
        }
    }
    Ok(())
}
