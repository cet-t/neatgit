// Appはアプリケーション全体のステータスを担当する

use color_eyre::eyre::Result;

use crate::git::model::GitService;

#[derive(Debug)]
pub struct App {
    pub is_quit: bool,
    pub screen: Screen,
    pub mode: Mode,
    pub input_command: String,
    pub git_service: GitService,
}

impl App {
    pub fn new() -> Result<Self> {
        let git_service = GitService::init()?;
        Ok(App {
            is_quit: false,
            screen: Screen::Log,
            mode: Mode::Normal,
            input_command: String::new(),
            git_service,
        })
    }
}

#[derive(Debug)]
pub enum Screen {
    File,
    Log,
    Branch,
}

#[derive(Debug)]
pub enum Mode {
    Normal,
    Command,
}
