//! Gitログ画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{
        Block, BorderType, List, ListItem, ListState, Paragraph, Scrollbar, ScrollbarOrientation,
        ScrollbarState,
    },
};

use crate::{
    app::Application,
    git::model::{Commit, DiffLineKind, Hunk, HunkHeader},
    ui::model::Mode,
};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let screen_state = &app.app_state.ui_state.log_screen_state;
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(area);
    let items = create_commit_list(&app.app_state.repo_state.commits);
    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("Commit Log ")
                .border_style(match screen_state.mode {
                    Mode::List => Style::new().green(),
                    _ => Style::new().white(),
                }),
        )
        .white()
        .highlight_style(Style::new().black().on_white());

    // スクロールバー
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None);
    let mut scrollbar_state = ScrollbarState::new(app.app_state.repo_state.commits.len())
        .position(screen_state.selection.selected_index);

    // リストステート
    let mut list_state = ListState::default();
    list_state.select(Some(screen_state.selection.selected_index));

    // 描画
    match app.app_state.ui_state.log_screen_state.mode {
        Mode::List => {
            frame.render_stateful_widget(list, area, &mut list_state);
            frame.render_stateful_widget(
                scrollbar,
                area.inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                &mut scrollbar_state,
            );
        }
        Mode::Detail => {
            frame.render_stateful_widget(list, left, &mut list_state);
            frame.render_stateful_widget(
                scrollbar,
                left.inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                &mut scrollbar_state,
            );

            // 詳細ペインの作成
            let commit = &app.app_state.repo_state.commits[app
                .app_state
                .ui_state
                .log_screen_state
                .selection
                .selected_index];
            let line_detail_pane = match &app.app_state.ui_state.log_screen_state.commit_detail {
                Some(d) => Paragraph::new(create_commit_detail(&d.hunks, commit))
                    .block(Block::bordered().border_type(BorderType::Rounded).green())
                    .white(),
                None => Paragraph::new(""),
            };

            frame.render_widget(line_detail_pane, right);
        }
    }
}

/// Hunk Headerの表示用Lineを生成
fn create_hunk_header(header: &HunkHeader) -> Line<'_> {
    let line = format!(
        "@ -{},{} +{},{} @",
        header.old_start, header.old_count, header.new_start, header.new_count
    );
    let mut spans: Vec<Span> = vec![];
    spans.push(Span::from(line).cyan());
    if let Some(sec) = &header.section {
        spans.push(Span::from(" "));
        spans.push(Span::from(sec));
    }
    Line::from(spans)
}

/// CommitsからList表示用のListItemの配列を作成
fn create_commit_list(commits: &Vec<Commit>) -> Vec<ListItem<'_>> {
    commits
        .iter()
        .map(|x| ListItem::from(&x.message as &str))
        .collect()
}

fn create_hunk_lines(hunk: &Hunk) -> Vec<Line<'_>> {
    let mut vec = vec![create_hunk_header(&hunk.header)];
    for line in &hunk.lines {
        let span = match line.kind {
            DiffLineKind::Add => Span::from(&line.text).green(),
            DiffLineKind::Delete => Span::from(&line.text).red(),
            _ => Span::from(&line.text).white(),
        };
        vec.push(Line::from(span));
    }
    vec
}

fn create_commit_detail<'a>(hunks: &'a Vec<Hunk>, commit: &'a Commit) -> Vec<Line<'a>> {
    let mut lines: Vec<Line<'_>> = vec![
        Line::from(format!("commit {}", &commit.hash)).yellow(),
        Line::from(format!("Author: {}", &commit.author)).white(),
        Line::from(""),
        Line::from(format!("    {}", &commit.message)).white(),
        Line::from(""),
    ];
    for hunk in hunks {
        lines.append(&mut create_hunk_lines(&hunk));
    }
    lines
}
