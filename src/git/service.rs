//! Git処理のサービスを提供する
use std::path::PathBuf;

use color_eyre::eyre::Result;

use crate::{
    git::{
        command,
        model::RepositoryState,
        parser::{parse_branch, parse_diff, parse_file, parse_log, parse_stash},
    },
    ui::model::CommitDetail,
};

/// GitServiceの責務は
#[derive(Debug, Clone)]
pub struct GitService {
    pub root_path: PathBuf,
}

impl GitService {
    /// GitServiceの初期化処理
    pub fn init(path: PathBuf) -> Self {
        GitService { root_path: path }
    }

    /// RepositoryStateの取得
    pub fn load_repository_state(&self) -> Result<RepositoryState> {
        Ok(RepositoryState {
            root_path: self.root_path.clone(),
            branches: parse_branch(command::branch(&self.root_path)?),
            commits: parse_log(command::log(&self.root_path)?),
            files: parse_file(command::status(&self.root_path)?),
            head: command::get_head(&self.root_path)?,
            stashes: parse_stash(command::stash_list(&self.root_path)?),
        })
    }

    /// コミット詳細のHunkを読み込み
    pub fn load_commit_detail(&self, hash: &str) -> Result<CommitDetail> {
        Ok(CommitDetail {
            hash: hash.to_string(),
            hunks: parse_diff(command::show_commit(&self.root_path, hash)?)?,
        })
    }

    // Gitで使える機能は以下に追加する
    // push

    /// pullコマンドを実行しGitの状態を返す
    pub fn pull(&self) -> Result<RepositoryState> {
        command::pull(&self.root_path)?;
        self.load_repository_state()
    }

    // fetch
    pub fn fetch(&self) -> Result<RepositoryState> {
        command::fetch(&self.root_path)?;
        self.load_repository_state()
    }
    // commit
    // merge
}

// Git root pathの取得
pub fn get_root_path() -> Result<PathBuf> {
    command::root_path()
}
