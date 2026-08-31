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
    git::model::{Commit, CommitDetail, DiffFile, DiffLineKind, DiffStat, Hunk, HunkHeader},
    ui::{
        common::{calc_stat_bar, create_stat_line, create_stat_summary},
        model::{Mode, StatLine},
    },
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
        .highlight_style(Style::new().black().on_green());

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
    match screen_state.mode {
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
            let mini_list = list.highlight_style(Style::new().white().on_gray());
            frame.render_stateful_widget(mini_list, left, &mut list_state);
            frame.render_stateful_widget(
                scrollbar,
                left.inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                &mut scrollbar_state,
            );

            let commit = &app.app_state.repo_state.commits[screen_state.selection.selected_index];
            let detail_lines = match screen_state.commit_detail.as_ref() {
                Some(d) => Some(create_commit_detail(d, &commit)),
                None => None,
            };
            let line_detail_pane = match detail_lines {
                Some(lines) => List::new(lines)
                    .block(Block::bordered().border_type(BorderType::Rounded).green())
                    .highlight_style(Style::new().black().on_green())
                    .white(),
                None => List::new(vec![""]),
            };

            let mut detail_list_state = ListState::default();
            detail_list_state.select(Some(screen_state.detail_scroll.selected_index));
            // スクロールバー
            let detail_scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(None);
            let mut detail_scrollbar_state =
                ScrollbarState::new(app.app_state.ui_state.log_screen_state.detail_len)
                    .position(screen_state.detail_scroll.selected_index);

            frame.render_stateful_widget(line_detail_pane, right, &mut detail_list_state);
            frame.render_stateful_widget(
                detail_scrollbar,
                right.inner(Margin {
                    horizontal: 0,
                    vertical: 1,
                }),
                &mut detail_scrollbar_state,
            );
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
        .map(|x| ListItem::from(Line::from(create_commit_line(x))))
        .collect()
}

/// コミットの表示行を作成
fn create_commit_line<'a>(commit: &'a Commit) -> Vec<Span<'a>> {
    let vec: Vec<Span<'_>> = vec![
        Span::from(&commit.hash[..8]).blue(),
        Span::from(" "),
        Span::from(&commit.time).yellow(),
        Span::from(" "),
        Span::from(&commit.author),
        Span::from(" "),
        Span::from(&commit.message),
    ];
    vec
}

/// Mergeコミットの場合の詳細表示へ表示行を作成
fn create_marge_line<'a>(commit: &'a Commit) -> Vec<Span<'a>> {
    let mut vec = vec![Span::from("Merge:")];
    for hash in &commit.parents {
        vec.push(Span::from(format!(" {}", &hash[..8])));
    }
    vec
}

fn create_hunk_lines<'a>(hunk: &'a Hunk) -> Vec<Line<'a>> {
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

fn create_diff_file_lines(file: &DiffFile) -> Vec<Line<'_>> {
    // TODO: バイナリファイルかどうかの判定
    // statを調べる
    let is_binary: bool = false;

    let mut lines: Vec<Line<'_>> = vec![];
    match (&file.old_name, &file.new_name) {
        (None, Some(new_name)) => {
            // 新規作成
            lines.push(Line::from(format!(
                "diff --git a/{}, b/{}",
                new_name, new_name
            )));
        }
        (Some(old_name), Some(new_name)) => {
            // 更新
            lines.push(Line::from(format!(
                "diff --git a/{}, b/{}",
                old_name, new_name
            )));
        }
        (Some(old_name), None) => {
            // 削除
            lines.push(Line::from(format!(
                "diff --git a/{}, b/{}",
                old_name, old_name
            )));
        }
        _ => {} // 新旧どちらもNoneの場合は何もしない
    }
    // hunksの追加
    if !is_binary {
        for hunk in &file.hunks {
            lines.append(&mut create_hunk_lines(hunk));
        }
    } else {
        // バリナリファイルである旨の記述
    }
    lines
}

/// CommitDetailを受け取って出力を構築
pub fn create_commit_detail<'a>(
    commit_detail: &'a CommitDetail,
    commit: &'a Commit,
) -> Vec<Line<'a>> {
    // Margeコミットか判定
    // 判定基準：親コミットを2以上持つこと
    let is_marge = commit.parents.len() > 1;
    let mut lines: Vec<Line<'_>> = if is_marge {
        vec![
            Line::from(format!("commit {}", &commit_detail.hash)).yellow(),
            Line::from(create_marge_line(commit)),
            Line::from(format!(
                "Author: {} <{}>",
                &commit_detail.author, &commit_detail.email
            ))
            .white(),
            Line::from(format!("Date:   {}", &commit_detail.date)),
            Line::from(""),
            Line::from(format!("    {}", &commit_detail.message.subject)).white(),
        ]
    } else {
        vec![
            Line::from(format!("commit {}", &commit_detail.hash)).yellow(),
            Line::from(format!(
                "Author: {} <{}>",
                &commit_detail.author, &commit_detail.email
            ))
            .white(),
            Line::from(format!("Date:   {}", &commit_detail.date)),
            Line::from(""),
            Line::from(format!("    {}", &commit_detail.message.subject)).white(),
        ]
    };

    for body in &commit_detail.message.bodys {
        lines.push(Line::from(format!("    {}", body)));
    }

    lines.push(Line::from(Span::from("")));
    lines.push(Line::from(Span::from("---")));

    for stat in calc_stat_bar(&commit_detail.stats) {
        let spans = create_stat_line(&stat);
        lines.push(Line::from(spans));
    }
    lines.push(create_stat_summary(&commit_detail.stats));

    lines.push(Line::from(Span::from("")));

    if !is_marge {
        for file in &commit_detail.files {
            lines.append(&mut create_diff_file_lines(file));
        }
    }
    lines
}
