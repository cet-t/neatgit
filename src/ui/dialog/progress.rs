//! プログレスダイアログの表示モジュール

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph, Widget},
};

use crate::{app::Application, ui::model::Dialog};

/// 進捗ダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::Progress(state)) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Percentage(50), Constraint::Length(3));
        // 描画内容
        let message = Line::from(state.text.clone());
        let pa = Paragraph::new(message)
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(" Progress ")
                    .light_cyan(),
            )
            .alignment(Alignment::Center);
        frame.render_widget(Clear, center);
        pa.render(center, frame.buffer_mut());
    }
}
