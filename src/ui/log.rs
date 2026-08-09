//! Gitログ画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    widgets::{Block, BorderType, List, ListItem, ListState},
};

use crate::{app::Application, git::model::Commit};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let screen_state = &app.app_state.ui_state.log_screen_state;
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    let items = create_commit_list(&app.app_state.repo_state.commits);
    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(" Log ")
                .cyan(),
        )
        .white()
        .highlight_style(Style::new().black().on_white());

    let mut list_state = ListState::default();
    list_state.select(Some(screen_state.selection.selected_index));
    let block_right = Block::bordered().border_type(BorderType::Rounded);

    frame.render_stateful_widget(list, left, &mut list_state);
    frame.render_widget(block_right, right);
}

/// CommitsからList表示用のListItemの配列を作成
fn create_commit_list(commits: &Vec<Commit>) -> Vec<ListItem<'_>> {
    commits
        .iter()
        .map(|x| ListItem::from(&x.message as &str))
        .collect()
}
