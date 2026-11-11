//! スタッシュ画面のUpdate機能を担当するモジュール

use color_eyre::eyre::Result;

use crate::{app::Application, git::runner};

/// スタッシュセーブ
pub fn save(app: &mut Application) -> Result<()> {
    if !app.app_state.ui_state.has_process() {
        let state = &mut app.app_state.ui_state.stash_screen_state;
        let message = std::mem::replace(&mut state.save_message, None);
        runner::exec_stash_save(app.git_service.clone(), app.sender.clone(), message);
    } else {
    }
    Ok(())
}
