// AppStateはアプリケーション全体のステータスを担当する

use crate::{git::{model::RepositoryState}, ui::model::UiState};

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

