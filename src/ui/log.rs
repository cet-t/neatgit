//! Gitログ画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    widgets::{
        Block, BorderType, List, ListItem, ListState, Scrollbar, ScrollbarOrientation,
        ScrollbarState,
    },
};

use crate::{app::Application, git::model::Commit, ui::model::Focus};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let screen_state = &app.app_state.ui_state.log_screen_state;
    let [_left, _right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    let items = create_commit_list(&app.app_state.repo_state.commits);
    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("Commit Log ")
                .border_style(match screen_state.focus {
                    Focus::Left => Style::new().green(),
                    Focus::Right => Style::new().white(),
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
    let _block_right = Block::bordered().border_type(BorderType::Rounded);

    // 描画
    frame.render_stateful_widget(list, area, &mut list_state);
    frame.render_stateful_widget(
        scrollbar,
        area.inner(Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );
    // frame.render_widget(block_right, right);
}

/// CommitsからList表示用のListItemの配列を作成
fn create_commit_list(commits: &Vec<Commit>) -> Vec<ListItem<'_>> {
    commits
        .iter()
        .map(|x| ListItem::from(&x.message as &str))
        .collect()
}
