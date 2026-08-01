use ratatui::Frame;

use crate::app::Application;

pub mod model;

/// 描画処理を行なう
pub fn render(frame: &mut Frame, _app: &Application) {
    frame.render_widget("Hello, World", frame.area());
}
