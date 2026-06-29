// Appはアプリケーション全体のステータスを担当する

#[derive(Debug)]
pub struct App {
    pub is_quit: bool,
    pub screen: Screen,
}

impl App {
    pub fn new() -> Self {
        App {
            is_quit: false,
            screen: Screen::Log,
        }
    }
}

#[derive(Debug)]
pub enum Screen {
    File,
    Log,
    Branch,
}
