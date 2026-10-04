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

/// コミット詳細の取得
pub fn exec_get_commit_hunk(git: GitService, sender: Sender<Message>, hash: impl Into<String>) {
    let hash = hash.into();
    thread::spawn(move || {
        let _ = match git.load_commit_detail(&hash) {
            Ok(cd) => sender.send(Message::CommitDetailFetched(cd)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}

/// Worktreeのdiffを取得する
pub fn exec_get_file_diff(git: GitService, sender: Sender<Message>) {
    thread::spawn(move || {
        let _ = match git.load_file_diff() {
            Ok(df) => sender.send(Message::FileDiffFetched(df)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}

/// indexのdiffを取得する
pub fn exec_get_staged_file_diff(git: GitService, sender: Sender<Message>) {
    thread::spawn(move || {
        let _ = match git.load_staged_file_diff() {
            Ok(df) => sender.send(Message::StagedFileDiffFetched(df)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}

pub fn exec_toggle_hunk_stage(
    git: GitService,
    sender: Sender<Message>,
    patch: impl Into<String>,
    reverse: bool,
) {
    let patch = patch.into();
    thread::spawn(move || {
        let _ = match git.toggle_stage_hunk(&patch, reverse) {
            Ok(st) => sender.send(Message::GitFinished(st)),
            Err(e) => sender.send(Message::GitFailed(e)),
        };
    });
}
pub fn exec_stage_file(git: GitService, sender: Sender<Message>, file: impl Into<String>) {
    let file = file.into();
    thread::spawn(move || match git.stage_file(&file) {
        Ok(st) => sender.send(Message::GitFinished(st)),
        Err(e) => sender.send(Message::GitFailed(e)),
    });
}

pub fn exec_unstage_file(git: GitService, sender: Sender<Message>, file: impl Into<String>) {
    let file = file.into();
    thread::spawn(move || match git.unstage_file(&file) {
        Ok(st) => sender.send(Message::GitFinished(st)),
        Err(e) => sender.send(Message::GitFailed(e)),
    });
}

pub fn exec_commit(git: GitService, sender: Sender<Message>, message: impl Into<String>) {
    let message = message.into();
    thread::spawn(move || match git.commit(&message) {
        Ok(st) => sender.send(Message::GitFinished(st)),
        Err(e) => sender.send(Message::GitFailed(e)),
    });
}

pub fn exec_load_log_by_branch(
    git: GitService,
    sender: Sender<Message>,
    branch: impl Into<String>,
) {
    let branch = branch.into();
    thread::spawn(move || match git.load_log_by_branch(&branch) {
        Ok(commits) => sender.send(Message::CommitLogFetched(commits)),
        Err(e) => sender.send(Message::GitFailed(e)),
    });
}

pub fn exec_switch_branch(git: GitService, sender: Sender<Message>, branch: impl Into<String>) {
    let branch = branch.into();
    thread::spawn(move || match git.switch_branch(&branch) {
        Ok(state) => sender.send(Message::GitFinished(state)),
        Err(e) => sender.send(Message::GitFailed(e)),
    });
}
