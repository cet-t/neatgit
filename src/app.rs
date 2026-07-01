// Appはアプリケーション全体のステータスを担当する

#[derive(Debug)]
pub struct App {
    pub is_quit: bool,
    pub screen: Screen,
    pub mode: Mode,
}

impl App {
    pub fn new() -> Self {
        App {
            is_quit: false,
            screen: Screen::Log,
            mode: Mode::Normal,
        }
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
    Command
}
