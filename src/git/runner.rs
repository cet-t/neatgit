//! GitRunner層: Git処理をワーカースレッドで実行し、Messageを返す責務を負う

use crate::{git::service::GitService, message::Message};

///  GitRepositoryの更新処理
pub fn run_refresh_repository_state(service: GitService) -> Message {
    todo!()
}
