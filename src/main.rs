pub mod app;
pub mod event;
pub mod git;
pub mod input;
pub mod message;
pub mod ui;
pub mod update;

use std::sync::mpsc;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::app::{AppState, Application};
use crate::git::service::{self, GitService};
use crate::input::event_to_message;
use crate::message::Message;
use crate::update::update;

fn main() -> Result<()> {
    // TODO: オプションにより起動モードを変更できるようにする
    // TODO: gitのバージョンを確認しバリデーション処理
    // GitServiceの作成
    let root_path = service::get_root_path()?;
    let git_service = GitService::init(root_path);
    let (sender, receiver) = mpsc::channel::<Message>();
    let app_state = AppState::default();
    let app = Application {
        app_state,
        git_service,
        sender,
        receiver,
    };
    let _ = app.sender.send(Message::Reload); // Gitリポジトリの初期化処
    // イベントポーリングをスタート
    event::start_event_polling(100, app.sender.clone());

    //以下、ループ内でメッセージの受信とappの更新を行なう
    let _ = ratatui::run(|terminal| run_app(terminal, app))?;

    Ok(())
}

/// アプリケーションを起動
fn run_app(terminal: &mut DefaultTerminal, mut app: Application) -> Result<()> {
    while !app.app_state.is_quit {
        let message = match app.receiver.recv()? {
            // TerminalEventはメッセージに変換
            Message::TerminalEvent(e) => event_to_message(&e, &mut app.app_state.ui_state),
            msg => msg,
        };
        let _ = update(message, &mut app)?;
        // TODO: イベントを受信する度に描画が発生する。Tickを受信すると、その度に描画が走るのでそれを防ぐ
        let _ = terminal.draw(|frame| ui::render(frame, &app));
    }
    Ok(())
}
