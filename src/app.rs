// AppStateはアプリケーション全体のステータスを担当する

use std::sync::mpsc;

use crate::{
    event::EventHandler,
    git::{model::RepositoryState, service::GitService},
    message::Message,
    ui::model::UiState,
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

#[derive(Debug)]
pub struct AppState {
    pub repo_state: RepositoryState,
    pub ui_state: UiState,
    pub is_quit: bool,
    pub config: Config,
}

// IDEA:
// 将来、GitServiceをオブジェクト化した場合にはApplicationにGitServiceを持たせる
#[derive(Debug)]
pub struct Application {
    pub app_state: AppState,
    pub git_service: GitService,
    pub sender: mpsc::Sender<Message>,
    pub receiver: mpsc::Receiver<Message>,
}
