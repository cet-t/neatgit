//! Messageを受けてAppStateの更新とGitServiceを介したGitコマンドの実行を行なうモジュール

use color_eyre::eyre::Result;

use crate::{app::Application, message::Message};

/// Messageを受けてAppState更新とGitコマンドの実行をする処理
pub fn update(message: Message, app: &mut Application) -> Result<()> {
    // ここに実装
    todo!()
}
