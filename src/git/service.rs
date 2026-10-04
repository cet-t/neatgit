//! Git処理のサービスを提供する
use std::path::PathBuf;

use color_eyre::eyre::Result;

use crate::git::{
    command,
    model::{Commit, CommitDetail, DiffFile, RepositoryState},
    parser::{parse_branch, parse_diff, parse_file, parse_log, parse_patch, parse_stash},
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
            commits: parse_log(command::log(&self.root_path, None)?),
            files: parse_file(command::status(&self.root_path)?),
            head: command::get_head(&self.root_path)?,
            stashes: parse_stash(command::stash_list(&self.root_path)?),
        })
    }

    /// コミット詳細のHunkを読み込み
    pub fn load_commit_detail(&self, hash: &str) -> Result<CommitDetail> {
        parse_diff(&command::show_commit(&self.root_path, hash)?)
    }

    /// worktreeのdiffを取得
    pub fn load_file_diff(&self) -> Result<Vec<DiffFile>> {
        let mut files = parse_patch(&command::show_diff(&self.root_path)?)?;
        let untracked = parse_file(command::status(&self.root_path)?);

        for file in untracked.into_iter().filter(|file| {
            file.index_status == crate::git::model::FileStatus::Untracked
                && file.worktree_status == crate::git::model::FileStatus::Untracked
        }) {
            let path = file.path.to_string_lossy();
            files.extend(parse_patch(&command::show_untracked_diff(
                &self.root_path,
                path.as_ref(),
            )?)?);
        }

        Ok(files)
    }

    /// indexのdiffを取得
    pub fn load_staged_file_diff(&self) -> Result<Vec<DiffFile>> {
        parse_patch(&command::show_staged_diff(&self.root_path)?)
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

    pub fn toggle_stage_hunk(&self, patch: &str, reverse: bool) -> Result<RepositoryState> {
        command::apply_cached_patch(&self.root_path, patch, reverse)?;
        self.load_repository_state()
    }
    /// ファイル単位でステージングする
    pub fn stage_file(&self, file: &str) -> Result<RepositoryState> {
        command::add_file(&self.root_path, file)?;
        self.load_repository_state()
    }

    /// ファイル単位でアンステージングする
    pub fn unstage_file(&self, file: &str) -> Result<RepositoryState> {
        command::restore_stage(&self.root_path, file)?;
        self.load_repository_state()
    }

    /// コミット実行し新ステータスを読み込む
    pub fn commit(&self, message: &str) -> Result<RepositoryState> {
        command::commit(&self.root_path, message)?;
        self.load_repository_state()
    }

    pub fn load_log_by_branch(&self, branch: &str) -> Result<Vec<Commit>> {
        Ok(parse_log(command::log(&self.root_path, Some(branch))?))
    }

    pub fn switch_branch(&self, branch: &str) -> Result<RepositoryState> {
        command::switch_branch(&self.root_path, branch)?;
        self.load_repository_state()
    }
}

// Git root pathの取得
pub fn get_root_path() -> Result<PathBuf> {
    command::root_path()
}
