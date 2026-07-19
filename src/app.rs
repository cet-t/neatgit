// Appはアプリケーション全体のステータスを担当する

use color_eyre::eyre::Result;

use crate::git::{model::RepositoryState, service::GitService};

// Config
#[derive(Debug)]
pub struct Config {}

#[derive(Debug)]
pub struct AppState {
    pub repo_state: RepositoryState,
    pub is_quit: bool,
    pub config: Config,
}
