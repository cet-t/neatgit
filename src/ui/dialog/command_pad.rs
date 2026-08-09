//! コマンドパッドダイアログの表示モジュール

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::Stylize,
    widgets::{Block, BorderType, Clear, Widget},
};

use crate::{app::Application, ui::model::Dialog};

/// 進捗ダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::CommandPalette(_)) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Percentage(50), Constraint::Length(3));
        // 描画内容
        let block = Block::bordered()
            .light_green()
            .border_type(BorderType::Rounded)
            .title(" Command Pad ");
        frame.render_widget(Clear, center);
        block.render(center, frame.buffer_mut());
    }
}
