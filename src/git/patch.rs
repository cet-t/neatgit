/// Hunk用のPatch生成に関するモジュール
use crate::{
    git::model::{DiffLineKind, Hunk},
    ui::model::DiffFileView,
};

/// 指定されたHunkをindexへ適用するためのunified diffを生成する。
pub fn create_hunk_patch(view: &DiffFileView, index: usize) -> String {
    let Some(hunk) = view.file.hunks.get(index) else {
        return String::new();
    };

    let Some(path) = view
        .file
        .new_name
        .as_deref()
        .or(view.file.old_name.as_deref())
    else {
        return String::new();
    };

    let old_name = view
        .file
        .old_name
        .as_deref()
        .map(|name| format!("a/{name}"))
        .unwrap_or_else(|| "/dev/null".to_string());
    let new_name = view
        .file
        .new_name
        .as_deref()
        .map(|name| format!("b/{name}"))
        .unwrap_or_else(|| "/dev/null".to_string());

    let mut patch = format!("diff --git a/{path} b/{path}\n");
    if let Some(mode) = &view.file.new_file_mode {
        patch.push_str("new file mode ");
        patch.push_str(mode);
        patch.push('\n');
    }
    if !view.file.index.is_empty() {
        patch.push_str("index ");
        patch.push_str(&view.file.index);
        patch.push('\n');
    }
    patch.push_str(&format!("--- {old_name}\n+++ {new_name}\n"));
    patch.push_str(&create_hunk_header(hunk));
    patch.push('\n');

    for line in &hunk.lines {
        match line.kind {
            DiffLineKind::Context | DiffLineKind::Add | DiffLineKind::Delete => {
                patch.push_str(&line.text);
                patch.push('\n');
            }
            DiffLineKind::Meta => {}
        }
    }

    patch
}

fn create_hunk_header(hunk: &Hunk) -> String {
    let header = &hunk.header;
    let section = header
        .section
        .as_deref()
        .map(|section| format!(" {section}"))
        .unwrap_or_default();

    format!(
        "@@ -{},{} +{},{} @@{section}",
        header.old_start, header.old_count, header.new_start, header.new_count
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        git::model::{DiffFile, DiffLine, HunkHeader},
        ui::model::HunkMeta,
    };

    fn view(file: DiffFile) -> DiffFileView {
        DiffFileView {
            file,
            hunks_meta: vec![HunkMeta {
                index: 0,
                start: 0,
                end: 0,
            }],
        }
    }

    #[test]
    fn creates_patch_for_modified_file_hunk() {
        let patch = create_hunk_patch(
            &view(DiffFile {
                old_name: Some("src/example.rs".to_string()),
                new_name: Some("src/example.rs".to_string()),
                index: "1234567..89abcde 100644".to_string(),
                new_file_mode: None,
                is_binary: false,
                hunks: vec![Hunk {
                    header: HunkHeader {
                        old_start: 10,
                        old_count: 2,
                        new_start: 10,
                        new_count: 2,
                        section: Some("fn example()".to_string()),
                    },
                    lines: vec![
                        DiffLine {
                            kind: DiffLineKind::Context,
                            text: " unchanged".to_string(),
                        },
                        DiffLine {
                            kind: DiffLineKind::Delete,
                            text: "-old".to_string(),
                        },
                        DiffLine {
                            kind: DiffLineKind::Add,
                            text: "+new".to_string(),
                        },
                    ],
                }],
            }),
            0,
        );

        assert_eq!(
            patch,
            "\
diff --git a/src/example.rs b/src/example.rs
index 1234567..89abcde 100644
--- a/src/example.rs
+++ b/src/example.rs
@@ -10,2 +10,2 @@ fn example()
 unchanged
-old
+new
"
        );
    }

    #[test]
    fn retains_a_blank_context_line_at_the_end_of_a_hunk() {
        let patch = create_hunk_patch(
            &view(DiffFile {
                old_name: Some("src/example.rs".to_string()),
                new_name: Some("src/example.rs".to_string()),
                index: "1234567..89abcde 100644".to_string(),
                new_file_mode: None,
                is_binary: false,
                hunks: vec![Hunk {
                    header: HunkHeader {
                        old_start: 1,
                        old_count: 2,
                        new_start: 1,
                        new_count: 2,
                        section: None,
                    },
                    lines: vec![
                        DiffLine {
                            kind: DiffLineKind::Context,
                            text: " unchanged".to_string(),
                        },
                        DiffLine {
                            kind: DiffLineKind::Context,
                            text: " ".to_string(),
                        },
                    ],
                }],
            }),
            0,
        );

        assert!(patch.ends_with(" unchanged\n \n"));
        assert!(!patch.contains("@@ -1,2 +1,2 @@\n\n"));
    }

    #[test]
    fn creates_patch_for_added_and_deleted_files() {
        let added = create_hunk_patch(
            &view(DiffFile {
                old_name: None,
                new_name: Some("new.txt".to_string()),
                index: "0000000..1234567 100644".to_string(),
                new_file_mode: Some("100644".to_string()),
                is_binary: false,
                hunks: vec![Hunk {
                    header: HunkHeader {
                        old_start: 0,
                        old_count: 0,
                        new_start: 1,
                        new_count: 1,
                        section: None,
                    },
                    lines: vec![DiffLine {
                        kind: DiffLineKind::Add,
                        text: "+new".to_string(),
                    }],
                }],
            }),
            0,
        );
        let deleted = create_hunk_patch(
            &view(DiffFile {
                old_name: Some("old.txt".to_string()),
                new_name: None,
                index: "1234567..0000000 100644".to_string(),
                new_file_mode: None,
                is_binary: false,
                hunks: vec![Hunk {
                    header: HunkHeader {
                        old_start: 1,
                        old_count: 1,
                        new_start: 0,
                        new_count: 0,
                        section: None,
                    },
                    lines: vec![DiffLine {
                        kind: DiffLineKind::Delete,
                        text: "-old".to_string(),
                    }],
                }],
            }),
            0,
        );

        assert!(added.contains("diff --git a/new.txt b/new.txt\n"));
        assert!(added.contains("new file mode 100644\n"));
        assert!(added.contains("--- /dev/null\n+++ b/new.txt\n"));
        assert!(deleted.contains("diff --git a/old.txt b/old.txt\n"));
        assert!(deleted.contains("--- a/old.txt\n+++ /dev/null\n"));
    }

    #[test]
    fn returns_empty_patch_for_unknown_hunk() {
        let patch = create_hunk_patch(&view(DiffFile::default()), 1);

        assert!(patch.is_empty());
    }
}
