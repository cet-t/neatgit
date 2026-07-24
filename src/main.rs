pub mod app;
pub mod event;
pub mod git;
pub mod ui;
pub mod update;
pub mod message;

use color_eyre::Result;

use crate::app::{AppState, Config};
use crate::event::EventHandler;
use crate::git::service;
use crate::ui::model::UiState;

fn main() -> Result<()> {
    // TODO: gitのバージョンを確認しバリデーション処理

    let _event_handler = EventHandler::new(250);
    let app_state = AppState {
        repo_state: service::load_repository_state()?,
        ui_state: UiState::default(),
        is_quit: false,
        config: Config::default(),
    };

    println!("{:?}", app_state);

    Ok(())
}

// fn app(terminal: &mut DefaultTerminal, app: &mut App, event_handler: EventHandler) -> Result<()> {
//     while !app.is_quit {
//         terminal.draw(|frame| ui::render(frame, app))?;
//         let _ = update(app, &event_handler);
//     }
//     Ok(())
// }
