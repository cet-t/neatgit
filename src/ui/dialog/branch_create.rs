/// ブランチ作成時の名前入力ダイアログの表示モジュール
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{app::Application, ui::model::Dialog};

/// ブランチ名入力ダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::BranchCreate { state: _, textarea }) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Length(54), Constraint::Length(4));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" New Branch Name ")
            .yellow();
        let inner = block.inner(center);

        let [text_area, guide_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(inner);

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from("  Create: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("ESC").green(),
        ]));
        // 描画処理
        frame.render_widget(block, center);
        frame.render_widget(textarea, text_area);
        frame.render_widget(guide, guide_area);
    }
}
