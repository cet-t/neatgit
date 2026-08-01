pub mod app;
pub mod event;
pub mod git;
pub mod input;
pub mod message;
pub mod ui;
pub mod update;

use std::sync::mpsc;

use color_eyre::Result;

use crate::app::{AppState, Application, Config};
use crate::git::model::RepositoryState;
use crate::git::service::{self, GitService};
use crate::message::Message;
use crate::ui::model::UiState;
use crate::update::update;

fn main() -> Result<()> {
    // TODO: オプションにより起動モードを変更できるようにする
    // TODO: gitのバージョンを確認しバリデーション処理
    // GitServiceの作成
    let git_service = GitService::init(service::get_root_path()?);
    let (sender, receiver) = mpsc::channel::<Message>();

    // TODO: Gitの非同期実行により受けとったMessageでRepositoryStateを初期化する
    let app_state = AppState {
        repo_state: RepositoryState::default(),
        ui_state: UiState::default(),
        is_quit: false,
        config: Config::default(),
    };
    let mut app = Application {
        app_state,
        git_service,
        sender,
        receiver,
    };
    app.sender.send(Message::Reload); // Gitリポジトリの初期化処
    // イベントポーリングをスタート
    event::start_event_polling(250, app.sender.clone());

    //以下、ループ内でメッセージの受信とappの更新を行なう
    let msg = app.receiver.recv()?;
    update(msg, &mut app);

    Ok(())
}

// fn app(terminal: &mut DefaultTerminal, app: &mut App, event_handler: EventHandler) -> Result<()> {
//     while !app.is_quit {
//         terminal.draw(|frame| ui::render(frame, app))?;
//         let _ = update(app, &event_handler);
//     }
//     Ok(())
// }
