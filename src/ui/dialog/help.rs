//! Helpダイアログの表示モジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{
        Block, BorderType, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    },
};
use unicode_width::UnicodeWidthStr;

use crate::{app::Application, ui::model::Dialog};

const KEY_COL_WIDTH: usize = 24;

struct HelpSection {
    title: &'static str,
    entries: &'static [(&'static str, &'static str)],
}

const HELP_SECTIONS: &[HelpSection] = &[
    HelpSection {
        title: "Global",
        entries: &[
            (
                "1 / 2 / 3 / 4",
                "Switch to Log / File / Branch / Stash screen",
            ),
            ("Tab", "Cycle to next screen"),
            ("R", "Reload repository state"),
            ("F", "Fetch from remote"),
            ("L", "Pull from remote"),
            ("P", "Push to remote"),
            (":", "Open Command Pad"),
            ("?", "Open / Close Help dialog"),
            ("q", "Quit application"),
        ],
    },
    HelpSection {
        title: "Log Screen (List)",
        entries: &[
            ("j / ↓, k / ↑", "Move cursor down / up"),
            ("Ctrl+d / PageDown", "Jump 10 commits down"),
            ("Ctrl+u / PageUp", "Jump 10 commits up"),
            ("Enter", "Show commit detail"),
            ("J / Shift+↓", "Multi-select down"),
            ("K / Shift+↑", "Multi-select up"),
            ("e", "Amend commit message"),
            ("r", "Reset to selected commit"),
            ("v", "Revert selected commit"),
        ],
    },
    HelpSection {
        title: "Log Screen (Detail / Multi-Select)",
        entries: &[
            ("j / ↓, k / ↑", "Scroll detail down / up"),
            ("Ctrl+d / PageDown", "Jump 10 lines down"),
            ("Ctrl+u / PageUp", "Jump 10 lines up"),
            ("J / Shift+↓, K / Shift+↑", "Extend multi-select range"),
            ("c", "Combine commits (Squash / Fixup)"),
            ("Esc", "Close detail / Exit multi-select"),
        ],
    },
    HelpSection {
        title: "File Screen (Files)",
        entries: &[
            ("j / ↓, k / ↑", "Move cursor down / up"),
            ("Ctrl+d / PageDown", "Jump 10 files down"),
            ("Ctrl+u / PageUp", "Jump 10 files up"),
            ("Enter", "Move focus to Hunk view"),
            ("u", "Stage / Unstage file"),
            ("c", "Commit staged changes"),
            ("s", "Stash save"),
            ("!", "Discard file changes"),
        ],
    },
    HelpSection {
        title: "File Screen (Staged / Unstaged Hunks)",
        entries: &[
            ("j / ↓, k / ↑", "Move cursor down / up"),
            ("Ctrl+d / PageDown", "Jump 10 lines down"),
            ("Ctrl+u / PageUp", "Jump 10 lines up"),
            ("u", "Stage / Unstage selected hunk"),
            ("!", "Discard selected hunk (Unstaged only)"),
            ("Ctrl+h / Ctrl+l", "Switch Unstaged <-> Staged Hunks"),
            ("Esc", "Return focus to Files"),
        ],
    },
    HelpSection {
        title: "Branch Screen (List)",
        entries: &[
            ("j / ↓, k / ↑", "Move cursor down / up"),
            ("Ctrl+d / PageDown", "Jump 10 branches down"),
            ("Ctrl+u / PageUp", "Jump 10 branches up"),
            ("Enter", "Show branch commit log"),
            ("s", "Switch to selected branch"),
            ("n", "Create new branch"),
            ("m", "Merge selected branch"),
            ("b", "Rebase onto selected branch"),
            ("d", "Delete selected branch"),
        ],
    },
    HelpSection {
        title: "Branch Screen (Detail)",
        entries: &[
            ("j / ↓, k / ↑", "Move cursor down / up"),
            ("Ctrl+d / PageDown", "Jump 10 commits down"),
            ("Ctrl+u / PageUp", "Jump 10 commits up"),
            ("c", "Cherry-pick selected commit"),
            ("Esc", "Close detail pane"),
        ],
    },
    HelpSection {
        title: "Stash Screen (List / Detail)",
        entries: &[
            ("j / k", "Move cursor / scroll down / up"),
            ("Ctrl+d / PageDown", "Jump 10 items / lines down"),
            ("Ctrl+u / PageUp", "Jump 10 items / lines up"),
            ("Enter", "Show stash patch (List)"),
            ("a / p / d", "Apply / Pop / Drop stash (List)"),
            ("Esc", "Close detail pane (Detail)"),
        ],
    },
    HelpSection {
        title: "Dialogs",
        entries: &[
            ("Enter", "Confirm / Execute"),
            ("Ctrl+s", "Submit commit / amend / squash message"),
            ("j / k / ↑ / ↓ / Tab", "Select / toggle option"),
            ("Esc", "Close dialog"),
        ],
    },
];

/// ヘルプ内容の全行を構築する
pub fn build_help_lines() -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for (idx, section) in HELP_SECTIONS.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(
            Span::from(format!(" [{}]", section.title)).yellow().bold(),
        ));
        for &(key, desc) in section.entries {
            lines.push(create_key_line(key, desc));
        }
    }
    lines
}

/// ヘルプ表示の総行数を返す
pub fn help_line_count() -> usize {
    build_help_lines().len()
}

fn create_key_line(key: &'static str, description: &'static str) -> Line<'static> {
    let key_width = UnicodeWidthStr::width(key);
    let padding = " ".repeat(KEY_COL_WIDTH.saturating_sub(key_width));
    Line::from(vec![
        Span::from("   "),
        Span::from(key).green().bold(),
        Span::from(padding),
        Span::from(description).white(),
    ])
}

/// Helpダイアログの描画
pub fn render(frame: &mut Frame, app: &mut Application, area: Rect) {
    if let Some(Dialog::Help(state)) = &mut app.app_state.ui_state.dialog {
        let width = if area.width > 10 {
            (area.width - 4).min(78)
        } else {
            area.width
        };
        let height = if area.height > 8 {
            (area.height - 4).min(38)
        } else {
            area.height
        };
        let center = area.centered(Constraint::Length(width), Constraint::Length(height));

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Help ")
            .cyan();
        let inner = block.inner(center);

        let [content_area, guide_area] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);

        let lines = build_help_lines();
        state.total_lines = lines.len();
        let max_scroll = lines.len().saturating_sub(content_area.height as usize);
        state.scroll.selected_index = state.scroll.selected_index.min(max_scroll);

        let body = Paragraph::new(lines).scroll((state.scroll.selected_index as u16, 0));

        let guide = Paragraph::new(Line::from(vec![
            Span::from(" Scroll: ").white(),
            Span::from("j/k or ↑/↓").green(),
            Span::from(" | Page: ").white(),
            Span::from("Ctrl+u/d").green(),
            Span::from(" | Close: ").white(),
            Span::from("ESC / ?").green(),
        ]));

        frame.render_widget(Clear, center);
        frame.render_widget(block, center);
        frame.render_widget(
            body,
            content_area.inner(Margin {
                horizontal: 1,
                vertical: 0,
            }),
        );
        frame.render_widget(guide, guide_area);

        if max_scroll > 0 {
            let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(None);
            let mut scrollbar_state =
                ScrollbarState::new(max_scroll + 1).position(state.scroll.selected_index);
            frame.render_stateful_widget(
                scrollbar,
                center.inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                &mut scrollbar_state,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::model::HelpDialogState;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn test_help_line_count_matches_built_lines() {
        let lines = build_help_lines();
        assert!(!lines.is_empty());
        assert_eq!(help_line_count(), lines.len());
    }

    #[test]
    fn test_render_help_dialog_and_clamp_scroll() {
        let mut app = Application {
            app_state: Default::default(),
            git_service: crate::git::service::GitService::init(".".into()),
            sender: std::sync::mpsc::channel().0,
            receiver: std::sync::mpsc::channel().1,
        };
        let total = help_line_count();
        let mut state = HelpDialogState::new(total);
        state.scroll.selected_index = 9999;
        app.app_state.ui_state.dialog = Some(Dialog::Help(state));

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("terminal init");
        terminal
            .draw(|frame| render(frame, &mut app, frame.area()))
            .expect("render help dialog");

        if let Some(Dialog::Help(state)) = &app.app_state.ui_state.dialog {
            assert!(state.scroll.selected_index < total);
        } else {
            panic!("Help dialog should remain open");
        }
    }

    #[test]
    fn test_render_help_dialog_small_terminal() {
        let mut app = Application {
            app_state: Default::default(),
            git_service: crate::git::service::GitService::init(".".into()),
            sender: std::sync::mpsc::channel().0,
            receiver: std::sync::mpsc::channel().1,
        };
        app.app_state.ui_state.dialog = Some(Dialog::Help(HelpDialogState::new(help_line_count())));

        let backend = TestBackend::new(20, 8);
        let mut terminal = Terminal::new(backend).expect("terminal init");
        terminal
            .draw(|frame| render(frame, &mut app, frame.area()))
            .expect("render help dialog on small terminal");
    }
}
