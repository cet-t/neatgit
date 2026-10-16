//! コミットメッセージ書き込み用のダイアログ表示モジュール

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use crate::{app::Application, ui::model::Dialog};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::Commit { state: _, textarea }) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Percentage(50), Constraint::Length(6));
        let [body, footer] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(center);
        let footer_text = Paragraph::new(Line::from(vec![
            Span::from("Commit: ").white(),
            Span::from("Ctrl + s").green(),
            Span::from(" | Close: ").white(),
            Span::from("ESC").green(),
        ]))
        .alignment(Alignment::Left)
        .green();

        // 描画
        frame.render_widget(Clear, center);
        frame.render_widget(textarea, body);
        frame.render_widget(footer_text, footer);
    }
}
