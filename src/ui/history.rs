//! 操作履歴の表示画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, BorderType},
};

use crate::app::Application;

pub fn render(frame: &mut Frame, _app: &Application, area: Rect) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Histroy ");
    frame.render_widget(block, area);
}
