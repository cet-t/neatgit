//! コミットメッセージ書き込み用のダイアログ表示モジュール

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};

use crate::{app::Application, message::Operation, ui::model::Dialog};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::Commit { state, textarea }) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Percentage(50), Constraint::Length(7));
        let block = Block::bordered()
            .title(match state.operation {
                Operation::Amend => " Edit Commit Message ",
                Operation::Commit => " Enter Commit Message ",
                Operation::RebaseSquash => " Edit Squash Commit Message ",
                _ => "",
            })
            .cyan()
            .border_type(ratatui::widgets::BorderType::Rounded);
        let [body, footer] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)])
            .areas(block.inner(center));
        let footer_text = Paragraph::new(Line::from(vec![
            Span::from("  Save: ").white(),
            Span::from("Ctrl + s").green(),
            Span::from(" | Close: ").white(),
            Span::from("ESC").green(),
        ]))
        .alignment(Alignment::Left)
        .green();

        // 描画
        frame.render_widget(Clear, center);
        frame.render_widget(block, center);
        frame.render_widget(textarea, body);
        frame.render_widget(footer_text, footer);
    }
}
