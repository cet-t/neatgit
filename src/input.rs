//! ユーザーからのインプットに関するモジュール
use crossterm::event::Event;

use crate::{
    message::Message,
    ui::model::{Dialog, Screen, UiState},
};

/// 各画面ごとのEventをMessageに変換
/// UiStateの状態は読み込みだけで更新はしない。
pub fn event_to_message(event: &Event, ui: &UiState) -> Message {
    match &ui.dialog {
        // ダイアログ
        Some(dialog) => match dialog {
            Dialog::CommandPalette(_) => handle_command_palette_event(event, dialog),
            Dialog::Commit(_) => handle_commit_dialog_event(event, dialog),
            Dialog::Progress(_) => handle_progress_dialog_event(event, dialog),
            Dialog::BranchCreate(_) => handle_branch_create_dialog_event(event, dialog),
        },
        // ダイアログなし(各スクリーンでの操作)
        None => match &ui.current_screen {
            Screen::Log => handle_log_screen_event(event, &ui.current_screen),
            Screen::Branch => Message::Quit,
            _ => Message::Quit,
        },
    }
}

/// コマンドパレットのキーバインドを定義
fn handle_command_palette_event(event: &Event, dialog: &Dialog) -> Message {
    todo!()
}

/// Progress Dialogのキーバインドを定義
fn handle_progress_dialog_event(event: &Event, dialog: &Dialog) -> Message {
    todo!()
}

/// Commit Dialogのキーバインドを定義
fn handle_commit_dialog_event(event: &Event, dialog: &Dialog) -> Message {
    todo!()
}

/// Branch Create Dialogのキーバインドを定義
fn handle_branch_create_dialog_event(event: &Event, dialog: &Dialog) -> Message {
    todo!()
}

/// グローバルイベントを定義
fn handle_global_evnet(event: &Event) -> Message {
    todo!()
}

/// ログスクリーンイベントの操作
fn handle_log_screen_event(event: &Event, screen: &Screen) -> Message {
    todo!()
}

/// ブランチスクリーンの操作
fn handle_branch_screen_event(event: &Event, screen: &Screen) -> Message {
    todo!()
}

/// スタッシュスクリーンの操作
fn handle_stash_screen_event(event: &Event, screen: &Screen) -> Message {
    todo!()
}

/// ファイルクリーンの操作
fn handle_file_screen_event(event: &Event, screen: &Screen) -> Message {
    todo!()
}
