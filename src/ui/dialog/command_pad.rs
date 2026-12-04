//! コマンドパッドダイアログの表示モジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Widget},
};

use crate::{app::Application, ui::model::Dialog};

/// 進捗ダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::CommandPalette { state: _, textarea }) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Percentage(50), Constraint::Length(5));
        // 描画内容
        let block = Block::bordered()
            .light_green()
            .border_type(BorderType::Rounded)
            .title(" Command Pad");
        let margin = Margin::new(1, 0);
        let inner = block.inner(center);
        let [input_area, guide_area] =
            Layout::vertical([Constraint::Length(2), Constraint::Length(1)]).areas(inner);
        let input_inner = input_area.inner(margin);

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from(" Exec: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("ESC").green(),
        ]));
        let text_block = Block::new().white();

        // 描画処理
        frame.render_widget(Clear, center);
        block.render(center, frame.buffer_mut());
        frame.render_widget(text_block, input_area);
        frame.render_widget(textarea, input_inner);
        frame.render_widget(guide, guide_area);
    }
}
