/// Reset処理実行前の確認ダイアログの表示モジュール
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, List, ListItem, Paragraph},
};

use crate::{app::Application, ui::model::Dialog};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::ResetConfirm(state)) = &app.app_state.ui_state.dialog {
        // レイアウト設定
        let center = area.centered(Constraint::Length(72), Constraint::Length(13));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Reset Commit ")
            .yellow();
        let inner = block.inner(center);

        let [target_area, list_area, guide_area] = Layout::vertical([
            Constraint::Length(4),
            Constraint::Length(6),
            Constraint::Length(1),
        ])
        .areas(inner);

        let target = Paragraph::new(vec![
            Line::from(vec![
                Span::from(" Target: ").white(),
                Span::from(&state.target_commit_hash).yellow().bold(),
            ]),
            Line::from(vec![
                Span::from(" Commit: ").white(),
                Span::from(&state.target_commit_message).white(),
            ]),
            Line::from(""),
            Line::from(" Select reset mode:"),
        ]);

        let options = [
            ("mixed", "Keep working tree; reset the index."),
            ("soft ", "Keep index and working tree unchanged."),
            ("hard ", "Reset both index and working tree."),
        ];
        let items = options
            .iter()
            .enumerate()
            .map(|(index, (mode, description))| {
                let selected = state.mode.selected_index == index;
                let marker = if selected { "  > (*) " } else { "    ( ) " };
                let mode_style = if selected {
                    Span::from(*mode).green().bold()
                } else {
                    Span::from(*mode).dark_gray()
                };
                let description_style = if selected {
                    Span::from(format!("  : {description}")).white()
                } else {
                    Span::from(format!("  : {description}")).dark_gray()
                };
                ListItem::new(Line::from(vec![
                    Span::from(marker).green().bold(),
                    mode_style,
                    description_style,
                ]))
            })
            .collect::<Vec<_>>();
        let list = List::new(items);

        // 操作ガイド
        let guide = Paragraph::new(Line::from(vec![
            Span::from(" Reset: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("ESC").green(),
            Span::from(" | Select: ").white(),
            Span::from("j/k or ↑/↓/").green(),
        ]))
        .alignment(ratatui::layout::HorizontalAlignment::Left);

        // 描画処理
        frame.render_widget(Clear, center);
        frame.render_widget(block, center);
        frame.render_widget(target, target_area);
        frame.render_widget(list, list_area);
        frame.render_widget(guide, guide_area);
    }
}
