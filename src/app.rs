// Appはアプリケーション全体のステータスを担当する

#[derive(Debug)]
pub struct App {
    pub is_quit: bool,
    pub screen: Screen,
    pub mode: Mode,
    pub input_command: String,
}

impl App {
    pub fn new() -> Self {
        App {
            is_quit: false,
            screen: Screen::Log,
            mode: Mode::Normal,
            input_command: String::new(),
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
