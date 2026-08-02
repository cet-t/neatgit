//! GitRunner層: Git処理をワーカースレッドで実行し、Messageを送信する責務を負う

use std::{sync::mpsc::Sender, thread};

use crate::{git::service::GitService, message::Message};

///  GitRepositoryの更新処理
pub fn exec_refresh_repository_state(git: GitService, sender: Sender<Message>) {
    thread::spawn(move || {
        let _ = match git.load_repository_state() {
            Ok(st) => sender.send(Message::GitFinished(st)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}

/// Git fetchの実行
pub fn exec_fetch(git: GitService, sender: Sender<Message>) {
    thread::spawn(move || {
        let _ = match git.fetch() {
            Ok(st) => sender.send(Message::GitFinished(st)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}
