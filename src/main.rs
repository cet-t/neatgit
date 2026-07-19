pub mod app;
pub mod event;
pub mod git;
pub mod ui;
pub mod update;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::app::AppState;
use crate::event::EventHandler;
use crate::git::service::GitService;

fn main() -> Result<()> {
    // TODO: gitのバージョンを確認しバリデーション処理
    let event_handler = EventHandler::new(250);
    let repo_state = GitService::load_repository_state()?;

    // ratatui::run(|terminal| app(terminal, &mut ap, event_handler))?;
    Ok(())
}

// fn app(terminal: &mut DefaultTerminal, app: &mut App, event_handler: EventHandler) -> Result<()> {
//     while !app.is_quit {
//         terminal.draw(|frame| ui::render(frame, app))?;
//         let _ = update(app, &event_handler);
//     }
//     Ok(())
// }
