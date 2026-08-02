//! Messageを受けてAppStateの更新とGitServiceを介したGitコマンドの実行を行なうモジュール

// NOTE:
// update() currently performs both state updates and starts asynchronous Git
// operations. If this function grows significantly or side effects become
// difficult to manage, consider separating command dispatch into a dedicated
// dispatcher.

use color_eyre::eyre::Result;

use crate::{
    app::Application,
    git::{model::RepositoryState, runner},
    message::Message,
    ui::model::{BranchDialogState, CommandDialogState, Dialog, ProgressDialogState, Screen},
};

/// Messageを受けてAppState更新とGitコマンドの実行をする処理
pub fn update(message: Message, app: &mut Application) -> Result<()> {
    match message {
        Message::Quit => quit(app),
        Message::Reload => reload(app),
        Message::Fetch => fetch(app),
        Message::GitFinished(state) => finish_git(state, app),
        Message::CloseDialog => close_dialog(app),
        Message::NavigateTo(screen) => navigate_to(screen, app),
        Message::OpenCommandPalette => open_command_pallet(app),
        Message::OpenBranchCreateDialog => open_branch_create_dialog(app),
        Message::OpenCommitDialog => open_commit_dialog(app),
        _ => {}
    };
    Ok(())
}

/// アプリケーションの終了処理
fn quit(app: &mut Application) {
    app.app_state.is_quit = true;
}

/// Git処理の終了処理
fn finish_git(state: RepositoryState, app: &mut Application) {
    app.app_state.repo_state = state;
    app.app_state.ui_state.dialog = None;
}

/// AppStateのリロード処理
fn reload(app: &mut Application) {
    let state = ProgressDialogState {
        text: "Reload Git Status".to_string(),
    };
    app.app_state.ui_state.dialog = Some(Dialog::Progress(state));
    runner::exec_refresh_repository_state(app.git_service.clone(), app.sender.clone());
}

/// Git fetch処理
fn fetch(app: &mut Application) {
    let state = ProgressDialogState {
        text: "Fetch...".to_string(),
    };
    app.app_state.ui_state.dialog = Some(Dialog::Progress(state));
    runner::exec_fetch(app.git_service.clone(), app.sender.clone());
}

/// ダイアログを閉じる
fn close_dialog(app: &mut Application) {
    app.app_state.ui_state.dialog = None;
}

/// スクリーン遷移
fn navigate_to(screen: Screen, app: &mut Application) {
    app.app_state.ui_state.current_screen = screen;
}

/// コマンドパレットを開く
fn open_command_pallet(app: &mut Application) {
    let state = CommandDialogState {};
    app.app_state.ui_state.dialog = Some(Dialog::CommandPalette(state));
}

/// Branch作成ダイアログを開く
fn open_branch_create_dialog(app: &mut Application) {
    let state = BranchDialogState {};
    app.app_state.ui_state.dialog = Some(Dialog::BranchCreate(state));
}

/// Commitダイアログを開く
fn open_commit_dialog(app: &mut Application) {
    let state = BranchDialogState {};
    app.app_state.ui_state.dialog = Some(Dialog::BranchCreate(state));
}
