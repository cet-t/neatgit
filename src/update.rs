//! Messageを受けてAppStateの更新とGitServiceを介したGitコマンドの実行を行なうモジュール

use color_eyre::eyre::Result;

use crate::{
    app::Application,
    git::{model::RepositoryState, runner},
    message::Message,
    ui::model::{Dialog, ProgressDialogState},
};

/// Messageを受けてAppState更新とGitコマンドの実行をする処理
pub fn update(message: Message, app: &mut Application) -> Result<()> {
    match message {
        Message::Quit => quit(app),
        Message::Reload => reload(app),
        Message::Fetch => fetch(app),
        Message::GitFinished(state) => finish_git(state, app),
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

fn fetch(app: &mut Application) {
    let state = ProgressDialogState {
        text: "Fetch...".to_string(),
    };
    app.app_state.ui_state.dialog = Some(Dialog::Progress(state));
    runner::exec_fetch(app.git_service.clone(), app.sender.clone());
}
