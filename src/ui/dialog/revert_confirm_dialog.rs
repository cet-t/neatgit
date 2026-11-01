/// Revert処理実行前の確認ダイアログ
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, List, ListItem, Paragraph},
};

use crate::{app::Application, ui::model::Dialog};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    if let Some(Dialog::RevertConfirmDialog(state)) = &app.app_state.ui_state.dialog {
        let height = if state.is_merge { 12 } else { 9 };
        let center = area.centered(Constraint::Length(72), Constraint::Length(height));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Revert Commit ")
            .yellow();
        let inner = block.inner(center);
        let [info_area, options_area, guide_area] = Layout::vertical([
            Constraint::Length(4),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        let info = Paragraph::new(vec![
            Line::from(vec![
                Span::from(" Target: ").white(),
                Span::from(&state.target_commit_hash).yellow().bold(),
            ]),
            Line::from(vec![
                Span::from(" Commit: ").white(),
                Span::from(&state.target_commit_message).white(),
            ]),
            Line::from(""),
            Line::from(if state.is_merge {
                " Select mainline parent:"
            } else {
                " Revert this commit?"
            }),
        ]);
        let options = if state.is_merge {
            List::new(
                (0..state.parent_count)
                    .map(|index| {
                        let selected = state.mainline.selected_index == index;
                        let marker = if selected { "  > " } else { "    " };
                        let hash = state
                            .parent_hashes
                            .get(index)
                            .map(|hash| &hash[..hash.len().min(7)])
                            .unwrap_or("unknown");
                        let number = format!("Parent {}", index + 1);
                        let style = if selected {
                            ratatui::style::Style::default()
                                .fg(ratatui::style::Color::Green)
                                .bold()
                        } else {
                            ratatui::style::Style::default().fg(ratatui::style::Color::DarkGray)
                        };
                        ListItem::new(Line::from(vec![
                            Span::from(marker).green().bold(),
                            Span::styled(number, style),
                            Span::raw("  "),
                            Span::styled(hash, style),
                        ]))
                    })
                    .collect::<Vec<_>>(),
            )
        } else {
            List::new(vec![ListItem::new(" Revert selected commit")])
        };
        let guide = Paragraph::new(Line::from(vec![
            Span::from(" Revert: ").white(),
            Span::from("Enter").green(),
            Span::from(" | Cancel: ").white(),
            Span::from("Esc").green(),
            if state.is_merge {
                Span::from(" | Select: j/k").green()
            } else {
                Span::raw("")
            },
        ]));
        frame.render_widget(Clear, center);
        frame.render_widget(block, center);
        frame.render_widget(info, info_area);
        frame.render_widget(options, options_area);
        frame.render_widget(guide, guide_area);
    }
}
