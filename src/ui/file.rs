//! ファイル画面の描画を担当するモジュール

use std::path::PathBuf;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::Span,
    widgets::{Block, BorderType, List, ListItem, ListState},
};

use crate::{
    app::Application,
    git::model::{DiffFile, FileStatus, GitFile},
    ui::common::create_diff_file_lines,
};

/// ファイル画面の描画
pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(area);
    let [top_right, bottom_right] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(right);

    let selected_index = app
        .app_state
        .ui_state
        .file_screen_state
        .file_select
        .selected_index;
    let selected_file_path = &app.app_state.repo_state.files[selected_index].path;
    let unstaged_files = &app.app_state.ui_state.file_screen_state.unstaged_diff_file;
    let staged_files = &app.app_state.ui_state.file_screen_state.staged_diff_file;
    let s_file: Option<&DiffFile> = select_diff_file(staged_files, selected_file_path);
    let u_file: Option<&DiffFile> = select_diff_file(unstaged_files, selected_file_path);

    let files_pane = List::new(create_index_file_list(&app.app_state.repo_state.files))
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("Staged Files"),
        )
        .highlight_style(Style::new().on_light_green());
    let staged_hunks_pane = List::new(if let Some(f) = s_file {
        create_diff_file_lines(f)
    } else {
        vec![]
    })
    .block(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title("Staged Files"),
    );
    let mut file_list_status = ListState::default();
    file_list_status.select(Some(
        app.app_state
            .ui_state
            .file_screen_state
            .file_select
            .selected_index,
    ));
    let unstaged_hunks_pane = List::new(if let Some(f) = u_file {
        create_diff_file_lines(f)
    } else {
        vec![]
    })
    .block(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title("Unstaged Files"),
    );
    frame.render_stateful_widget(files_pane, left, &mut file_list_status);
    frame.render_widget(staged_hunks_pane, top_right);
    frame.render_widget(unstaged_hunks_pane, bottom_right);
}

fn create_index_file_list(files: &[GitFile]) -> Vec<ListItem<'_>> {
    files.iter().map(|f| create_file_item_line(f)).collect()
}

fn create_worktree_file_list(files: &[GitFile]) -> Vec<ListItem<'_>> {
    files
        .iter()
        .filter(|f| f.worktree_status != FileStatus::Unmodified)
        .map(|f| create_file_item_line(f))
        .collect()
}

/// ファイルの表示行を生成
fn create_file_item_line<'a>(file: &'a GitFile) -> ListItem<'a> {
    ListItem::new({
        if file.index_status != FileStatus::Unmodified
            && file.worktree_status != FileStatus::Unmodified
        {
            Span::from(format!("◐  {}", file.path.to_string_lossy())).yellow()
        } else if file.index_status != FileStatus::Unmodified {
            Span::from(format!("●  {}", file.path.to_string_lossy())).blue()
        } else {
            Span::from(format!("○  {}", file.path.to_string_lossy()))
        }
    })
}

fn select_diff_file<'a>(files: &'a [DiffFile], file_path: &'a PathBuf) -> Option<&'a DiffFile> {
    files
        .iter()
        .find(|&x| x.old_name == Some(file_path.to_string_lossy().to_string()))
}

/// ファイル状態を記号に変換
fn convert_file_state(_file: &GitFile) -> &str {
    todo!()
}

/// Hunkラインを作成
fn create_hunk_line() {}
