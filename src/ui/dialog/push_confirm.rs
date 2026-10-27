/// Push処理実行前の確認ダイアログの表示モジュール
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Widget},
};

use crate::{app::Application, ui::model::Dialog};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::PushConfirm(state)) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Length(54), Constraint::Length(8));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Confrim push ")
            .yellow();
        let inner = block.inner(center);

        let [msg_area, guide_area] =
            Layout::vertical([Constraint::Length(5), Constraint::Length(1)]).areas(inner);

        let msg = Paragraph::new(vec![
            Line::from(Span::from(format!("  Push Branch: {}", &state.branch_name)).white()),
            Line::from(Span::from(format!("  Remote:      {}", &state.remote)).white()),
            Line::from(""),
            Line::from("  Are you sure you want to push?").white(),
        ]);

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from("  OK: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("ESC").green(),
        ]));

        // 描画処理
        frame.render_widget(Clear, center);
        block.render(center, frame.buffer_mut());
        msg.render(msg_area, frame.buffer_mut());
        guide.render(guide_area, frame.buffer_mut());
    }
}
