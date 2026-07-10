// Gitコマンドを実行しその結果を解析する

use std::process::Command;

use color_eyre::eyre::Result;

pub fn exec_status() -> Result<String> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn exec_log() -> Result<String> {
    let output = Command::new("git")
        .args(["log", "--pretty=format:%H|%P|%an|%ad|%s"])
        .output()?;
    Ok(String::from_utf8(output.stdout)?)
}

pub fn exec_fetch() -> Result<()> {
    let _ = Command::new("git").args(["fetch"]).output()?;
    Ok(())
}
