//! UI表示に共通の処理を行なうモジュール

use ratatui::{
    style::Stylize,
    text::{Line, Span},
};
use unicode_width::UnicodeWidthStr;

use crate::{
    git::model::{Commit, CommitDetail, DiffStat},
    ui::model::StatLine,
};

const MAX_GRAPH_WIDTH: usize = 50; // スタットグラフの最大表示幅

/// スタットバー表示の計算
pub fn calc_stat_bar(diff_stats: &Vec<DiffStat>) -> Vec<StatLine> {
    // 最大変更量の計算
    let max_changes = diff_stats
        .iter()
        .map(|stat| stat.add.unwrap_or(0) + stat.delete.unwrap_or(0))
        .max()
        .unwrap_or(0);

    // ファイル名の最大文字幅を算出
    let max_file_width = diff_stats
        .iter()
        .map(|stat| UnicodeWidthStr::width(stat.name.as_str()))
        .max()
        .unwrap_or(0);

    let max_changes_width = diff_stats
        .iter()
        .map(|stat| {
            UnicodeWidthStr::width(
                (stat.add.unwrap_or(0) + stat.delete.unwrap_or(0))
                    .to_string()
                    .as_str(),
            )
        })
        .max()
        .unwrap_or(0);

    // 最大計算量で割り返した値でバー表示用の計算をする
    diff_stats
        .iter()
        .map(|stat| {
            let total = stat.add.unwrap_or(0) + stat.delete.unwrap_or(0);
            let add = if total > MAX_GRAPH_WIDTH {
                if max_changes != 0 {
                    stat.add.unwrap_or(0) * MAX_GRAPH_WIDTH / max_changes
                } else {
                    0
                }
            } else {
                stat.add.unwrap_or(0)
            };

            let del = if total > MAX_GRAPH_WIDTH {
                if max_changes != 0 {
                    stat.delete.unwrap_or(0) * MAX_GRAPH_WIDTH / max_changes
                } else {
                    0
                }
            } else {
                stat.delete.unwrap_or(0)
            };

            let name_padding =
                max_file_width.saturating_sub(UnicodeWidthStr::width(stat.name.as_str()));
            let changes_padding = max_changes_width
                .saturating_sub(UnicodeWidthStr::width(total.to_string().as_str()));
            StatLine {
                file_name: (&stat.name as &str).to_string(),
                name_padding,
                changes_padding,
                add,
                del,
                total,
            }
        })
        .collect()
}

/// スタット表示部分の作成
pub fn create_stat_line(stat: &StatLine) -> Vec<Span<'static>> {
    vec![
        Span::from(stat.file_name.clone()).blue(),
        Span::from(" ".repeat(stat.name_padding)),
        Span::from(format!(" | ")),
        Span::from(" ".repeat(stat.changes_padding)),
        Span::from(stat.total.to_string()),
        Span::from(" "),
        Span::from("+".repeat(stat.add)).green(),
        Span::from("-".repeat(stat.del)).red(),
    ]
}

/// スタットサマリーの作成
pub fn create_stat_summary(stats: &Vec<DiffStat>) -> Line<'static> {
    let file_cnt = stats.len();
    let add_sum: usize = stats.iter().map(|stat| stat.add.unwrap_or(0)).sum();
    let del_sum: usize = stats.iter().map(|stat| stat.delete.unwrap_or(0)).sum();
    Line::from(format!(
        "{} file changed, {} insertions(+), {} deletitons(-)",
        file_cnt, add_sum, del_sum
    ))
}

/// コミット詳細表示行の計算
pub fn calc_commit_detail_row(commit_detail: &CommitDetail, commit: &Commit) -> usize {
    let is_marge = commit.parents.len() > 1;
    let header_len = if is_marge { 8 } else { 7 };
    let message_body_len = commit_detail.message.bodys.len();
    let stat_len = &commit_detail.stats.len() + 2;
    let file_cnt = &commit_detail.files.len();
    let hunk_header_cnt = &commit_detail
        .files
        .iter()
        .map(|file| file.hunks.len())
        .sum::<usize>();
    let total_hunks = &commit_detail
        .files
        .iter()
        .map(|file| {
            file.hunks
                .iter()
                .map(|hunk| hunk.lines.len())
                .sum::<usize>()
        })
        .sum();
    let total = header_len + message_body_len + stat_len + file_cnt + hunk_header_cnt + total_hunks;
    total
}

#[cfg(test)]
mod test {
    use crate::{
        git::{model::Commit, parser},
        ui::log,
    };

    use super::*;

    #[test]
    fn test_calc_stat_bar() {
        let stats = vec![
            DiffStat {
                name: "src/update.rs".into(),
                add: Some(19),
                delete: Some(50),
            },
            DiffStat {
                name: "src/file.rs".into(),
                add: Some(150),
                delete: Some(3),
            },
            DiffStat {
                name: "src/dialog.rs".into(),
                add: None,
                delete: Some(40),
            },
        ];

        let lines = calc_stat_bar(&stats);

        // グラフの数値のテスト
        assert_eq!(69, lines[0].total);
        assert_eq!(19 * MAX_GRAPH_WIDTH / 153, lines[0].add);
        assert_eq!(50 * MAX_GRAPH_WIDTH / 153, lines[0].del);
        assert_eq!(150 * MAX_GRAPH_WIDTH / 153, lines[1].add);
        assert_eq!(0, lines[2].add);
        assert_eq!(40, lines[2].del);

        // Paddingのテスト
        assert_eq!(0, lines[0].name_padding);
        assert_eq!(2, lines[1].name_padding);
        assert_eq!(0, lines[2].name_padding);
        assert_eq!(1, lines[0].changes_padding);
        assert_eq!(0, lines[1].changes_padding);
        assert_eq!(1, lines[2].changes_padding);
    }

    #[test]
    fn test_calc_commit_detail_row() {
        let output = "\
Commit:369c43fd16fd6336ab8e582e81484b7d89214010
Author:Code Author
Email:sample@example.com
Date:2026-08-15T17:22:18+09:00
Subject:feat: show more details in commit log
Message-body:
- 各画面の状態のモデル作成
- Config作成
- ダイアログの状態モデル作成


15\t9\tsrc/input.rs
2\t0\tsrc/message.rs
93\t17\tsrc/ui/log.rs
8\t1\tsrc/ui/model.rs
13\t7\tsrc/update.rs

diff --git a/src/input.rs b/src/input.rs
index a733d03..ea3707a 100644
--- a/src/input.rs
+++ b/src/input.rs
@@ -4,7 +4,7 @@ use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
 use crate::{
     message::Message,
     ui::model::{
-        BranchDialogState, CommandDialogState, CommitDialogState, Dialog, Screen, UiState,
+        BranchDialogState, CommandDialogState, CommitDialogState, Dialog, Mode, Screen, UiState,
     },
 };
 
@@ -98,14 +98,20 @@ fn handle_branch_create_dialog_event(_event: &KeyEvent, _dialog: &BranchDialogSt
 }
 
 /// ログスクリーンイベントの操作
-fn handle_log_screen_event(event: &KeyEvent, _state: &crate::ui::model::LogScreenState) -> Message {
-    match event.code {
-        KeyCode::Down => Message::SelectNext,
-        KeyCode::Char('j') => Message::SelectNext,
-        KeyCode::Up => Message::SelectPrev,
-        KeyCode::Char('k') => Message::SelectPrev,
-        KeyCode::Enter => Message::CommitSelected,
-        _ => Message::None,
+fn handle_log_screen_event(event: &KeyEvent, state: &crate::ui::model::LogScreenState) -> Message {
+    match state.mode {
+        Mode::List => match event.code {
+            KeyCode::Down => Message::SelectNext,
+            KeyCode::Char('j') => Message::SelectNext,
+            KeyCode::Up => Message::SelectPrev,
+            KeyCode::Char('k') => Message::SelectPrev,
+            KeyCode::Enter => Message::CommitSelected,
+            _ => Message::None,
+        },
+        Mode::Detail => match event.code {
+            KeyCode::Esc => Message::CommitDetailClosed,
+            _ => Message::None,
+        },
     }
 }
diff --git a/src/update.rs b/src/update.rs
index a590b37..b862239 100644
--- a/src/update.rs
+++ b/src/update.rs
@@ -13,7 +13,7 @@ use crate::{
     git::{model::RepositoryState, runner},
     message::Message,
     ui::model::{
-        BranchDialogState, CommandDialogState, CommitDetail, CommitDialogState, Dialog, Focus,
+        BranchDialogState, CommandDialogState, CommitDetail, CommitDialogState, Dialog, Mode,
         OperationLogKind, ProgressDialogState, Screen,
     },
 };
@@ -35,6 +35,7 @@ pub fn update(message: Message, app: &mut Application) -> Result<()> {
         Message::SelectPrev => select_prev(app),
         Message::CommitSelected => select_commit(app),
         Message::CommitDetailFetched(cd) => set_commit_detail(app, cd),
+        Message::CommitDetailClosed => close_commit_detail(app),
         _ => {}
     };
     Ok(())
"
        .to_string();
        let commit = Commit {
            hash: "369c43fd16fd6336ab8e582e81484b7d89214010".to_string(),
            parents: vec!["369c43fd16fd6336ab8e582e81484b7d89214010".to_string()],
            author: "Code Author".to_string(),
            time: "2026-08-15T17:22:18+09:00".to_string(),
            message: "feat: show more details in commit log".to_string(),
        };
        let commit_detail = parser::parse_diff(&output).expect("failed parse commit detail");
        let cnt = calc_commit_detail_row(&commit_detail, &commit);
        let len = log::create_commit_detail(&commit_detail, &commit).len();
        assert_eq!(cnt, len);
    }
}
