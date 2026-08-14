use std::path::PathBuf;

// Gitリポジトリのスナップショット
#[derive(Debug, Default)]
pub struct RepositoryState {
    pub root_path: std::path::PathBuf,
    pub branches: Vec<Branch>,
    pub commits: Vec<Commit>,
    pub head: String,
    pub files: Vec<GitFile>,
    pub stashes: Vec<Stash>,
}

impl RepositoryState {
    /// 現在のHEADが指しているブランチを取得する
    pub fn current_branch(&self) -> Option<&Branch> {
        self.branches.iter().find(|b| b.is_head)
    }
}

#[derive(Debug)]
pub struct Commit {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub time: String,
    pub message: String,
}

#[derive(Debug)]
pub struct Stash {
    pub id: String,
    pub commit: String,
    pub message: String,
}

#[derive(Debug)]
pub struct StashDetail {
    pub stash: Stash,
    pub files: Vec<GitFile>,
}

#[derive(Debug)]
pub struct Branch {
    pub name: String,
    pub is_head: bool,
}

#[derive(Debug)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

#[derive(Debug)]
pub struct Hunk {
    pub header: HunkHeader,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug)]
pub struct HunkHeader {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub section: Option<String>,
}

#[derive(Debug)]
pub struct GitFile {
    pub path: PathBuf,
    pub index_status: FileStatus,
    pub worktree_status: FileStatus,
}

/// HunkのDiffの種類
#[derive(Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Add,
    Delete,
    Meta,
}

// Fileの状態
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Unmodified,
    Added,
    Modified,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Conflicted,
}
