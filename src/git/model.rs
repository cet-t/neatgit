use std::process::Command;

use color_eyre::eyre::Result;

#[derive(Debug)]
pub struct Commit {
    hash: String,
    parents: Vec<String>,
    author: String,
    time: String,
    message: String,
}

// このサービスを通じてAppはGitを操作する
#[derive(Debug)]
pub struct GitService {
    commits: Vec<Commit>,
}

impl GitService {
    // 初期化してgitコミットログをオブジェクト化する
    pub fn init(&self) -> Result<Self> {
        let output = String::from_utf8(Command::new("git").args(["status", "--porcelain"]).output()?.stdout)?;
        let commits = parse_log(output);
        let service = GitService { commits };
        Ok(service)
    }
}

fn parse_log(output: String) -> Vec<Commit> {
    // TODO: git logの結果をオブジェクトに変換
    unimplemented!()
}
