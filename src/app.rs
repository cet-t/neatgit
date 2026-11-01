// AppStateはアプリケーション全体のステータスを担当する

use std::{fs, path::PathBuf, sync::mpsc};

use color_eyre::eyre::Result;
use ratatui::DefaultTerminal;

use crate::{
    event,
    git::{
        model::RepositoryState,
        service::{self, GitService},
    },
    input::event_to_message,
    message::Message,
    ui::{self, model::UiState},
    update::update,
};

// Config
#[derive(Debug)]
pub struct Config {
    pub editor: String,
    pub polling_interval: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            editor: "vi".to_string(),
            polling_interval: 260,
        }
    }
}

#[derive(Debug, Default)]
pub struct AppState {
    pub repo_state: RepositoryState,
    pub ui_state: UiState,
    pub is_quit: bool,
    pub config: Config,
}

#[derive(Debug)]
pub struct Application {
    pub app_state: AppState,
    pub git_service: GitService,
    pub sender: mpsc::Sender<Message>,
    pub receiver: mpsc::Receiver<Message>,
}

/// クライアントの起動
pub fn run() -> Result<()> {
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
    let _ = ratatui::run(|terminal| run_loop(terminal, app))?;

    Ok(())
}

/// loopを起動
fn run_loop(terminal: &mut DefaultTerminal, mut app: Application) -> Result<()> {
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

/// エディターヘルパーとしてGitファイルを上書き
pub fn copy_file(from: &PathBuf, to: &PathBuf) -> Result<()> {
    fs::copy(from, to)?;
    Ok(())
}
