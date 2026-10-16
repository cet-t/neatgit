//! ブランチ削除オプションダイアログの表示モジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::{
    app::Application,
    ui::model::{BranchDeleteOption, Dialog},
};

/// ブランチ削除オプションダイアログの描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::BranchDelete(state)) = &app.app_state.ui_state.dialog {
        // レイアウト設定（画面中央に表示）
        let center = area.centered(Constraint::Length(54), Constraint::Length(8));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Delete Branch ")
            .yellow();
        let inner = block.inner(center);

        let [msg_area, normal_area, force_area, guide_area] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .areas(inner);

        // 削除対象ブランチ名メッセージ
        let msg = Paragraph::new(Line::from(vec![
            Span::from("  Delete branch ").white(),
            Span::from(format!("'{}'", state.branch_name))
                .yellow()
                .bold(),
            Span::from("?").white(),
        ]));

        // オプション選択肢
        let is_normal = state.selected_option == BranchDeleteOption::Normal;
        let normal_line = if is_normal {
            Line::from(vec![
                Span::from("  > ").green().bold(),
                Span::from("(*) Normal (-d)").green().bold(),
                Span::from(" : Delete if fully merged").white(),
            ])
        } else {
            Line::from(vec![
                Span::from("    "),
                Span::from("( ) Normal (-d)").dark_gray(),
                Span::from(" : Delete if fully merged").dark_gray(),
            ])
        };

        let force_line = if !is_normal {
            Line::from(vec![
                Span::from("  > ").red().bold(),
                Span::from("(*) Force  (-D)").red().bold(),
                Span::from(" : Delete even if unmerged").white(),
            ])
        } else {
            Line::from(vec![
                Span::from("    "),
                Span::from("( ) Force  (-D)").dark_gray(),
                Span::from(" : Delete even if unmerged").dark_gray(),
            ])
        };

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from("  Select: ").white(),
            Span::from("↑/↓/j/k").green(),
            Span::from(" | Delete: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("ESC").green(),
        ]));

        // レンダリング
        frame.render_widget(Clear, center);
        frame.render_widget(block, center);
        frame.render_widget(msg, msg_area);
        frame.render_widget(Paragraph::new(normal_line), normal_area);
        frame.render_widget(Paragraph::new(force_line), force_area);
        frame.render_widget(guide, guide_area);
    }
}
