//! UI表示に共通の処理を行なうモジュール

use ratatui::{
    style::Stylize,
    text::{Line, Span},
};
use unicode_width::UnicodeWidthStr;

use crate::{git::model::DiffStat, ui::model::StatLine};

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

#[cfg(test)]
mod test {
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
}
