/// ブランチ作成時の名前入力ダイアログの表示モジュール
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{app::Application, ui::model::Dialog};

/// ブランチ名入力ダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::BranchCreate { state: _, textarea }) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Length(54), Constraint::Length(5));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" New Branch Name ")
            .cyan();
        let inner = block.inner(center);

        let [input, guide_area] =
            Layout::vertical([Constraint::Length(2), Constraint::Length(1)]).areas(inner);
        let input_block = Block::new().white();
        let text_area = input.inner(Margin::new(1, 0));

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from(" Create: "),
            Span::from("Enter").green(),
            Span::from(" | Cancel: "),
            Span::from("ESC").green(),
        ]))
        .white();
        // 描画処理
        frame.render_widget(block, center);
        frame.render_widget(input_block, input);
        frame.render_widget(textarea, text_area);
        frame.render_widget(guide, guide_area);
    }
}
