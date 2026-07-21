// Gitコマンドを実行する

use std::{path::PathBuf, process::Command};

use color_eyre::eyre::Result;

pub fn status() -> Result<String> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn log() -> Result<String> {
    let output = Command::new("git")
        .args(["log", "--pretty=format:%H|%P|%an|%ad|%s"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn branch() -> Result<String> {
    let output = Command::new("git")
        .args(["branch", "--format=%(HEAD)%09%(refname:short)"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

// fetchの実行
pub fn fetch() -> Result<()> {
    let _ = Command::new("git").args(["fetch"]).output()?;
    Ok(())
}

// Gitのrootを取得
pub fn root_path() -> Result<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()?;
    Ok(PathBuf::from(String::from_utf8(output.stdout)?))
}

// stash listを取得
pub fn stash_list() -> Result<String> {
    let output = Command::new("git")
        .args(["stash", "list", "--format=%gd|%H|%gs"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

// HEADを取得
pub fn get_head() -> Result<String> {
    let output = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    Ok(String::from_utf8(output.stdout)?)
}
