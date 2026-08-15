use color_eyre::eyre::{OptionExt, Result};

use crate::git::model::{
    Branch, Commit, DiffLine, DiffLineKind, FileStatus, GitFile, Hunk, HunkHeader, Stash,
};
use std::{path::PathBuf, vec};

// git stashの結果からStash配列を生成
pub fn parse_stash(output: String) -> Vec<Stash> {
    let mut stashes: Vec<Stash> = vec![];
    for line in output.lines() {
        let mut fields = line.split("|");
        stashes.push(Stash {
            id: fields.next().unwrap().to_string(),
            commit: fields.next().unwrap().to_string(),
            message: fields.next().unwrap().to_string(),
        });
    }
    stashes
}

fn parse_status_char(c: char) -> FileStatus {
    match c {
        '.' => FileStatus::Unmodified,
        'M' => FileStatus::Modified,
        'A' => FileStatus::Added,
        'D' => FileStatus::Deleted,
        'R' => FileStatus::Renamed,
        'C' => FileStatus::Copied,
        '?' => FileStatus::Untracked,
        'U' | 'u' => FileStatus::Conflicted,
        _ => FileStatus::Unmodified,
    }
}

fn split_git_status_line(line: &str, num_prefix_tokens: usize) -> Option<(Vec<&str>, &str)> {
    let mut tokens = Vec::new();
    let mut char_indices = line.char_indices().peekable();

    while tokens.len() < num_prefix_tokens {
        // Skip leading whitespace for this token
        while let Some(&(_, c)) = char_indices.peek() {
            if c.is_whitespace() {
                char_indices.next();
            } else {
                break;
            }
        }

        let start = match char_indices.peek() {
            Some(&(idx, _)) => idx,
            None => break,
        };

        // Consume until whitespace
        while let Some(&(_, c)) = char_indices.peek() {
            if !c.is_whitespace() {
                char_indices.next();
            } else {
                break;
            }
        }

        let end = match char_indices.peek() {
            Some(&(idx, _)) => idx,
            None => line.len(),
        };

        tokens.push(&line[start..end]);
    }

    if tokens.len() == num_prefix_tokens {
        // Skip any whitespace before the rest of the line (the path)

        while let Some(&(_, c)) = char_indices.peek() {
            if c.is_whitespace() {
                char_indices.next();
            } else {
                break;
            }
        }
        let rest_start = match char_indices.peek() {
            Some(&(idx, _)) => idx,
            None => line.len(),
        };
        Some((tokens, &line[rest_start..]))
    } else {
        None
    }
}

// git statusの出力をGitFileに変換する
pub fn parse_file(output: String) -> Vec<GitFile> {
    let mut files = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
            continue;
        }

        // Determine line type by inspecting first character/token
        let first_char = trimmed.chars().next();
        match first_char {
            Some('1') => {
                // Ordinary changed entries:
                // 1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>
                if let Some((tokens, path)) = split_git_status_line(trimmed, 8) {
                    let xy = tokens[1];
                    if xy.len() == 2 {
                        let mut chars = xy.chars();
                        let index_char = chars.next().unwrap();
                        let worktree_char = chars.next().unwrap();
                        files.push(GitFile {
                            path: PathBuf::from(path),
                            index_status: parse_status_char(index_char),
                            worktree_status: parse_status_char(worktree_char),
                        });
                    }
                }
            }
            Some('2') => {
                // Renamed or copied entries:
                // 2 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <X><score> <path><sep><origPath>
                if let Some((tokens, rest)) = split_git_status_line(trimmed, 9) {
                    let xy = tokens[1];
                    let path_part = rest.split(['\t', '\0']).next().unwrap_or("");
                    if !path_part.is_empty() && xy.len() == 2 {
                        let mut chars = xy.chars();
                        let index_char = chars.next().unwrap();
                        let worktree_char = chars.next().unwrap();
                        files.push(GitFile {
                            path: PathBuf::from(path_part),
                            index_status: parse_status_char(index_char),
                            worktree_status: parse_status_char(worktree_char),
                        });
                    }
                }
            }
            Some('u') => {
                // Unmerged entries:
                // u <xy> <sub> <m1> <m2> <m3> <mW> <h1> <h2> <h3> <path>
                if let Some((_, path)) = split_git_status_line(trimmed, 10) {
                    files.push(GitFile {
                        path: PathBuf::from(path),
                        index_status: FileStatus::Conflicted,
                        worktree_status: FileStatus::Conflicted,
                    });
                }
            }
            Some('?') => {
                // Untracked entries:
                // ? <path>
                if let Some((_, path)) = split_git_status_line(trimmed, 1) {
                    files.push(GitFile {
                        path: PathBuf::from(path),
                        index_status: FileStatus::Untracked,
                        worktree_status: FileStatus::Untracked,
                    });
                }
            }
            _ => {}
        }
    }
    files
}

pub fn parse_log(output: String) -> Vec<Commit> {
    let mut commits = Vec::new();
    for line in output.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 5 {
            continue;
        }
        let hash = parts[0].to_string();
        let parents = parts[1].split_whitespace().map(|s| s.to_string()).collect();
        let author = parts[2].to_string();
        let time = parts[3].to_string();
        let message = parts[4..].join("|");

        commits.push(Commit {
            hash,
            parents,
            author,
            time,
            message,
        });
    }
    commits
}

pub fn parse_branch(output: String) -> Vec<Branch> {
    let mut branches = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let is_head = trimmed.starts_with('*');
        let name = if is_head {
            trimmed.trim_start_matches('*').trim().to_string()
        } else {
            trimmed.to_string()
        };
        branches.push(Branch { name, is_head });
    }
    branches
}

/// git diffの解析を行う
pub fn parse_diff(output: String) -> Result<Vec<Hunk>> {
    let mut hunks = vec![];
    let mut diff_lines: Vec<DiffLine> = vec![];
    for line in output.lines() {
        if line.starts_with("@@") {
            // hunk headerを検出
            diff_lines = vec![];
            hunks.push(Hunk {
                header: parse_hunk_header(line)?,
                lines: diff_lines,
            })
        } else {
            if hunks.len() > 0 {
                let index = hunks.len() - 1;
                match line.as_bytes().first() {
                    Some(b'+') => {
                        hunks[index].lines.push(DiffLine {
                            kind: DiffLineKind::Add,
                            text: line.to_string(),
                        });
                    }
                    Some(b'-') => {
                        hunks[index].lines.push(DiffLine {
                            kind: DiffLineKind::Delete,
                            text: line.to_string(),
                        });
                    }
                    Some(b' ') => {
                        hunks[index].lines.push(DiffLine {
                            kind: DiffLineKind::Context,
                            text: line.to_string(),
                        });
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(hunks)
}

/// Hunk Headeの解析
fn parse_hunk_header(line: &str) -> Result<HunkHeader> {
    let line = line.strip_prefix("@@ ").ok_or_eyre("invalid hunk header")?;

    let (ranges, section) = line.split_once(" @@").ok_or_eyre("invalid hunk header")?;

    let mut ranges = ranges.split_whitespace();

    let old = ranges.next().ok_or_eyre("invalid hunk header")?;
    let new = ranges.next().ok_or_eyre("invalid hunk header")?;

    // old: "-10,7"
    // new: "+10,8"

    let (old_start, old_count) = parse_range(old)?;
    let (new_start, new_count) = parse_range(new)?;

    Ok(HunkHeader {
        old_start,
        old_count,
        new_start,
        new_count,
        section: (!section.is_empty()).then(|| section.trim_start().to_owned()),
    })
}

/// rengeの解析
fn parse_range(range: &str) -> Result<(usize, usize)> {
    let range = range
        .strip_prefix(['-', '+'])
        .ok_or_eyre("invalid hunk range")?;

    let mut parts = range.split(',');

    let start = parts.next().unwrap().parse()?;
    let count = parts.next().unwrap_or("1").parse()?;

    Ok((start, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::model::{DiffLineKind, FileStatus};
    use std::path::PathBuf;

    #[test]
    fn test_parse_log() {
        let output = "\
2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a|1f893e43b2f8a846c98c19959e8f192b67f1a8e8 1a23b5c6d7e8f90a1b2c3d4e5f6a7b8c9d0e1f2a|Kuro|Fri Jul 10 13:00:00 2026 +0900|Initial commit
1f893e43b2f8a846c98c19959e8f192b67f1a8e8||Kuro|Fri Jul 10 12:50:00 2026 +0900|First commit | test version\
".to_string();
        let commits = parse_log(output);
        assert_eq!(commits.len(), 2);

        assert_eq!(commits[0].hash, "2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a");
        assert_eq!(
            commits[0].parents,
            vec![
                "1f893e43b2f8a846c98c19959e8f192b67f1a8e8".to_string(),
                "1a23b5c6d7e8f90a1b2c3d4e5f6a7b8c9d0e1f2a".to_string()
            ]
        );
        assert_eq!(commits[0].author, "Kuro");
        assert_eq!(commits[0].time, "Fri Jul 10 13:00:00 2026 +0900");
        assert_eq!(commits[0].message, "Initial commit");

        assert_eq!(commits[1].hash, "1f893e43b2f8a846c98c19959e8f192b67f1a8e8");
        assert!(commits[1].parents.is_empty());
        assert_eq!(commits[1].author, "Kuro");
        assert_eq!(commits[1].time, "Fri Jul 10 12:50:00 2026 +0900");
        assert_eq!(commits[1].message, "First commit | test version");
    }

    #[test]
    fn test_parse_log_edge_cases() {
        // 不正な行、空行、足りない項目はスキップされること
        let output = "\
invalid_line_no_delimiters
hash|parents|author|time (missing message)
||||
a|b|c|d|
\
"
        .to_string();
        let commits = parse_log(output);
        // "||||" は5つのパートがあるのでパースされる (メッセージは空)
        // "a|b|c|d|" も5つのパートがあるのでパースされる (メッセージは空)
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].hash, "");
        assert_eq!(commits[0].message, "");
        assert_eq!(commits[1].hash, "a");
        assert_eq!(commits[1].message, "");
    }

    #[test]
    fn test_parse_branch() {
        let output = "*\tmain\n\tdevelop\n\tfeature/login\n".to_string();

        let branches = parse_branch(output);

        assert_eq!(branches.len(), 3);
        assert!(branches[0].is_head);
        assert_eq!(branches[0].name, "main");

        assert!(!branches[1].is_head);
        assert_eq!(branches[1].name, "develop");
    }

    #[test]
    fn test_parse_branch_edge_cases() {
        // リモートブランチや特殊なフォーマット
        let output = "\
* (HEAD detached at 1234567)
  remotes/origin/main
  \
"
        .to_string();
        let branches = parse_branch(output);
        assert_eq!(branches.len(), 2);
        assert!(branches[0].is_head);
        assert_eq!(branches[0].name, "(HEAD detached at 1234567)");
        assert!(!branches[1].is_head);
        assert_eq!(branches[1].name, "remotes/origin/main");
    }

    #[test]
    fn test_parse_file() {
        let output = "\
# branch.oid 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a
# branch.head main
# branch.upstream origin/main
# branch.ab +0 -0
1 .M N... 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a src/git/parser.rs
1 M. N... 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a src/git/model.rs
1 MM N... 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a src/git/command.rs
1 A. N... 100644 100644 100644 0000000000000000000000000000000000000000 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a newfile.txt
1 D. N... 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 0000000000000000000000000000000000000000 deleted.txt
2 R. N... 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a R100 renamed_dest.txt\trenamed_src.txt
u UU N... 100644 100644 100644 100644 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a 2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a conflicted.txt
? untracked.txt
? path with spaces.txt
! ignored.txt
".to_string();

        let files = parse_file(output);
        assert_eq!(files.len(), 9);

        assert_eq!(files[0].path, PathBuf::from("src/git/parser.rs"));
        assert_eq!(files[0].index_status, FileStatus::Unmodified);
        assert_eq!(files[0].worktree_status, FileStatus::Modified);

        assert_eq!(files[1].path, PathBuf::from("src/git/model.rs"));
        assert_eq!(files[1].index_status, FileStatus::Modified);
        assert_eq!(files[1].worktree_status, FileStatus::Unmodified);

        assert_eq!(files[2].path, PathBuf::from("src/git/command.rs"));
        assert_eq!(files[2].index_status, FileStatus::Modified);
        assert_eq!(files[2].worktree_status, FileStatus::Modified);

        assert_eq!(files[3].path, PathBuf::from("newfile.txt"));
        assert_eq!(files[3].index_status, FileStatus::Added);
        assert_eq!(files[3].worktree_status, FileStatus::Unmodified);

        assert_eq!(files[4].path, PathBuf::from("deleted.txt"));
        assert_eq!(files[4].index_status, FileStatus::Deleted);
        assert_eq!(files[4].worktree_status, FileStatus::Unmodified);

        assert_eq!(files[5].path, PathBuf::from("renamed_dest.txt"));
        assert_eq!(files[5].index_status, FileStatus::Renamed);
        assert_eq!(files[5].worktree_status, FileStatus::Unmodified);

        assert_eq!(files[6].path, PathBuf::from("conflicted.txt"));
        assert_eq!(files[6].index_status, FileStatus::Conflicted);
        assert_eq!(files[6].worktree_status, FileStatus::Conflicted);

        assert_eq!(files[7].path, PathBuf::from("untracked.txt"));
        assert_eq!(files[7].index_status, FileStatus::Untracked);
        assert_eq!(files[7].worktree_status, FileStatus::Untracked);

        assert_eq!(files[8].path, PathBuf::from("path with spaces.txt"));
        assert_eq!(files[8].index_status, FileStatus::Untracked);
        assert_eq!(files[8].worktree_status, FileStatus::Untracked);

        let empty_files = parse_file("".to_string());
        assert!(empty_files.is_empty());

        let invalid_files = parse_file("invalid line status\n1 XY\n2 R.".to_string());
        assert!(invalid_files.is_empty());
    }

    #[test]
    fn test_parse_stash() {
        let output = "\
stash@{0}|7c4dcea974c3c35ece3e4f46c36c2c7ccb56a834|WIP on feature/app-state: 8665ff2 fixup! [WIP] 一時コミット
stash@{1}|e269fbaab8631d7b790752e1cec9756bcdf83577|On feature/app-state: 保管
".to_string();
        let stashes = parse_stash(output);
        assert_eq!(stashes.len(), 2);
        assert_eq!(stashes[0].id, "stash@{0}");
        assert_eq!(
            stashes[0].commit,
            "7c4dcea974c3c35ece3e4f46c36c2c7ccb56a834"
        );
        assert_eq!(
            stashes[0].message,
            "WIP on feature/app-state: 8665ff2 fixup! [WIP] 一時コミット"
        );
        assert_eq!(stashes[1].id, "stash@{1}");
        assert_eq!(
            stashes[1].commit,
            "e269fbaab8631d7b790752e1cec9756bcdf83577"
        );
        assert_eq!(stashes[1].message, "On feature/app-state: 保管");
    }

    #[test]
    fn test_parse_diff() {
        let output = "\
diff --git a/src/ui/log.rs b/src/ui/log.rs
index b0142a1..d43851d 100644
--- a/src/ui/log.rs
+++ b/src/ui/log.rs
@@ -2,12 +2,15 @@
 
 use ratatui::{
     Frame,
-    layout::{Constraint, Layout, Rect},
+    layout::{Constraint, Layout, Margin, Rect},
     style::{Style, Stylize},
-    widgets::{Block, BorderType, List, ListItem, ListState},
+    widgets::{
+        Block, BorderType, List, ListItem, ListState, Scrollbar, ScrollbarOrientation,
+        ScrollbarState,
+    },
 };
 
-use crate::{app::Application, git::model::Commit};
+use crate::{app::Application, git::model::Commit, ui::model::Focus};
 
 pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
     let screen_state = &app.app_state.ui_state.log_screen_state;
@@ -18,17 +21,37 @@ pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
         .block(
             Block::bordered()
                 .border_type(BorderType::Rounded)
-                .title(\" Log \")
-                .cyan(),
+                .title(\"Commit Log \")
+                .border_style(match screen_state.focus {
+                    Focus::Left => Style::new().green(),
+                    Focus::Right => Style::new().white(),
+                }),
         )
         .white()
         .highlight_style(Style::new().black().on_white());
 
+    // スクロールバー
+    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
+        .begin_symbol(None)
+        .end_symbol(None);
+    let mut scrollbar_state = ScrollbarState::new(app.app_state.repo_state.commits.len())
+        .position(screen_state.selection.selected_index);
+
"
        .to_string();

        if let Ok(hunks) = parse_diff(output) {
            assert_eq!(hunks[0].header.old_start, 2);
            assert_eq!(hunks[0].header.old_count, 12);
            assert_eq!(hunks[0].header.new_start, 2);
            assert_eq!(hunks[0].header.new_count, 15);
            assert_eq!(hunks[0].lines[0].text, " ");
            assert_eq!(hunks[0].lines[0].kind, DiffLineKind::Context);
            assert_eq!(hunks[0].lines[1].text, " use ratatui::{");
            assert_eq!(hunks[0].lines[1].kind, DiffLineKind::Context);
            assert_eq!(
                hunks[0].lines[3].text,
                "-    layout::{Constraint, Layout, Rect},"
            );
            assert_eq!(hunks[0].lines[3].kind, DiffLineKind::Delete);
            assert_eq!(
                hunks[0].lines[4].text,
                "+    layout::{Constraint, Layout, Margin, Rect},"
            );
            assert_eq!(hunks[0].lines[4].kind, DiffLineKind::Add);
            assert_eq!(hunks[1].header.old_start, 18);
            assert_eq!(hunks[1].header.old_count, 17);
            assert_eq!(hunks[1].header.new_start, 21);
            assert_eq!(hunks[1].header.new_count, 37);
            assert_eq!(hunks[1].lines[0].text, "         .block(");
            assert_eq!(hunks[1].lines[0].kind, DiffLineKind::Context);
            assert_eq!(hunks[1].lines[3].text, "-                .title(\" Log \")");
            assert_eq!(hunks[1].lines[3].kind, DiffLineKind::Delete);
            assert_eq!(
                hunks[1].lines[7].text,
                "+                    Focus::Left => Style::new().green(),"
            );
            assert_eq!(hunks[1].lines[7].kind, DiffLineKind::Add);
        }
    }

    #[test]
    fn test_parse_hunk_header() {
        let input =
            "@@ -18,17 +21,37 @@ pub fn render(frame: &mut Frame, app: &Application, area: Rect) {";
        if let Ok(header) = parse_hunk_header(input) {
            assert_eq!(header.old_start, 18);
            assert_eq!(header.old_count, 17);
            assert_eq!(header.new_start, 21);
            assert_eq!(header.new_count, 37);
            assert_eq!(
                header.section,
                Some(
                    "pub fn render(frame: &mut Frame, app: &Application, area: Rect) {".to_string()
                )
            );
        } else {
            assert!(false);
        }
    }

    #[test]
    fn test_parse_range() {
        let input = vec!["-18,17", "+21,37"];
        if let Ok((s, c)) = parse_range(input[0]) {
            assert_eq!(s, 18);
            assert_eq!(c, 17);
        }

        if let Ok((s, c)) = parse_range(input[1]) {
            assert_eq!(s, 21);
            assert_eq!(c, 37);
        }
    }
}
