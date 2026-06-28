// Appはアプリケーション全体のステータスを担当する

#[derive(Debug)]
pub struct App {
    pub is_quit: bool,
    pub mode: Mode,
}

impl App {
    pub fn new() -> Self {
        App {
            is_quit: false,
            mode: Mode::File,
        }
    }
}

#[derive(Debug)]
pub enum Mode {
    File,
    Log,
    Branch,
}
