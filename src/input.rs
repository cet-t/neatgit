//! ユーザーからのインプットに関するモジュール
use crossterm::event::{Event, KeyCode, KeyEvent};

use crate::{
    message::Message,
    ui::model::{Dialog, Screen, UiState},
};

/// 各画面ごとのEventをMessageに変換
/// UiStateの状態は読み込みだけで更新はしない。
pub fn event_to_message(event: &Event, ui: &UiState) -> Message {
    // ダイアログありの場合、グローバルキーはESCのみ
    // スクリーン状態ではグローバルは1~4, q, P, L, F, :
    match event {
        Event::Key(e) => handle_key_event(e, ui),
        _ => unimplemented!(),
    }
}

/// キーイベントの設定
fn handle_key_event(event: &KeyEvent, ui: &UiState) -> Message {
    if let Some(dialog) = &ui.dialog {

        // ダイアログ共通のイベント
        if let Some(msg) = handle_dialog_common_event(event) {
            return msg;
        }

        // ダイアログのキーバインド
        let msg = match dialog {
            Dialog::Commit(_) => handle_commit_dialog_event(event, &dialog),
            _ => Message::None,
        };
        return msg;
    } else {
        // グローバルキーバインド
        if let Some(msg) = handle_global_evnet(event) {
            return msg;
        } 

        // 各スクリーンのキーバインド
        let msg = match &ui.current_screen {
            Screen::Log => handle_log_screen_event(event, &Screen::Log),
            _ => Message::None,
        };
        return msg;
    }
}

/// グローバルキーバインドを定義
fn handle_global_evnet(event: &KeyEvent) -> Option<Message> {
    match event.code {
        KeyCode::Char('q') => Some(Message::Quit),
        KeyCode::Char('F') => Some(Message::Fetch),
        KeyCode::Char(':') => Some(Message::OpenCommandPalette),
        KeyCode::Char('P') => Some(Message::Push),
        KeyCode::Char('L') => Some(Message::Pull),
        KeyCode::Char('S') => Some(Message::StashSave),
        KeyCode::Char('1') => Some(Message::NavigateTo(Screen::Log)),
        KeyCode::Char('2') => Some(Message::NavigateTo(Screen::File)),
        KeyCode::Char('3') => Some(Message::NavigateTo(Screen::Branch)),
        KeyCode::Char('4') => Some(Message::NavigateTo(Screen::Stash)),
        _ => None,
    }
}

/// ダイアログの共通イベント
fn handle_dialog_common_event(event: &KeyEvent) -> Option<Message> {
    match event.code {
        KeyCode::Esc => Some(Message::CloseDialog),
        _ => None,
    }
}

/// コマンドパレットのキーバインドを定義
fn handle_command_palette_event(event: &KeyEvent, dialog: &Dialog) -> Message {
    todo!()
}

/// Progress Dialogのキーバインドを定義
fn handle_progress_dialog_event(event: &KeyEvent, dialog: &Dialog) -> Message {
    todo!()
}

/// Commit Dialogのキーバインドを定義
fn handle_commit_dialog_event(event: &KeyEvent, dialog: &Dialog) -> Message {
    todo!()
}

/// Branch Create Dialogのキーバインドを定義
fn handle_branch_create_dialog_event(event: &KeyEvent, dialog: &Dialog) -> Message {
    todo!()
}

/// ログスクリーンイベントの操作
fn handle_log_screen_event(event: &KeyEvent, screen: &Screen) -> Message {
    todo!()
}

/// ブランチスクリーンの操作
fn handle_branch_screen_event(event: &KeyEvent, screen: &Screen) -> Message {
    todo!()
}

/// スタッシュスクリーンの操作
fn handle_stash_screen_event(event: &KeyEvent, screen: &Screen) -> Message {
    todo!()
}

/// ファイルクリーンの操作
fn handle_file_screen_event(event: &KeyEvent, screen: &Screen) -> Message {
    todo!()
}
