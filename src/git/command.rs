// Gitコマンドを実行する

use std::{path::PathBuf, process::Command};

use color_eyre::eyre::Result;

fn execute(path: &PathBuf, command: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(command)
        .current_dir(path)
        .args(args)
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn status(path: &PathBuf) -> Result<String> {
    execute(path, "git", &["status", "--porcelain"])
    // let output = Command::new("git")
    //     .current_dir(path)
    //     .args(["status", "--porcelain"])
    //     .output()?;
    // Ok(String::from_utf8(output.stdout)?)
}

pub fn log(path: &PathBuf) -> Result<String> {
    let output = Command::new("git")
        .current_dir(path)
        .args(["log", "--pretty=format:%H|%P|%an|%ad|%s"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn branch(path: &PathBuf) -> Result<String> {
    let output = Command::new("git")
        .current_dir(path)
        .args(["branch", "--format=%(HEAD)%09%(refname:short)"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

/// fetchの実行
pub fn fetch(path: &PathBuf) -> Result<()> {
    let _ = Command::new("git")
        .current_dir(path)
        .args(["fetch"])
        .output()?;
    Ok(())
}

// Gitのrootを取得
pub fn root_path() -> Result<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()?;
    Ok(PathBuf::from(String::from_utf8(output.stdout)?.trim()))
}

// stash listを取得
pub fn stash_list() -> Result<String> {
    let output = Command::new("git")
        .args(["stash", "list", "--format=%gd|%H|%gs"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

/// HEADを取得
pub fn get_head() -> Result<String> {
    let output = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    Ok(String::from_utf8(output.stdout)?)
}

/// Git pull コマンド
pub fn pull(path: &PathBuf) -> Result<()> {
    let _ = Command::new("git")
        .current_dir(path)
        .args(["pull"])
        .output()?;
    Ok(())
}

