//! ブランチ画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Block, BorderType},
};

use crate::app::Application;

pub fn render(frame: &mut Frame, _app: &Application, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    let block_left = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Branch ");
    let block_right = Block::bordered().border_type(BorderType::Rounded);
    frame.render_widget(block_left, left);
    frame.render_widget(block_right, right);
}
