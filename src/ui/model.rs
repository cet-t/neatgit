use crate::git::model::{CommitDetail, DiffFile};

// UIの状態を保持する構造体
#[derive(Debug, Default)]
pub struct UiState {
    pub current_screen: Screen,
    pub dialog: Option<Dialog>,
    pub log_screen_state: LogScreenState,
    pub file_screen_state: FileScreenState,
    pub branch_screen_state: BranchScreenState,
    pub stash_screen_state: StashScreenState,
    pub operation_log: Vec<OperationLog>,
}

impl UiState {
    // 操作ログの追加処理
    pub fn add_log(&mut self, text: impl Into<String>, kind: OperationLogKind) {
        self.operation_log.push(OperationLog::new(text, kind));
    }
}

// 画面内のペイン/領域フォーカス
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    #[default]
    Left,
    Right,
}

// 共通のリスト選択・スクロール状態
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListSelection {
    pub selected_index: usize,
    pub scroll_offset: usize,
}

impl ListSelection {
    pub fn select_next(&mut self, item_count: usize) {
        if item_count == 0 {
            self.selected_index = 0;
            self.scroll_offset = 0;
            return;
        }
        if self.selected_index + 1 < item_count {
            self.selected_index += 1;
        }
    }

    pub fn select_prev(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(1);
    }

    pub fn clamp(&mut self, item_count: usize) {
        if item_count == 0 {
            self.selected_index = 0;
            self.scroll_offset = 0;
        } else if self.selected_index >= item_count {
            self.selected_index = item_count - 1;
        }
    }
}

// Screen State
#[derive(Debug, Default)]
pub struct LogScreenState {
    pub selection: ListSelection,
    pub mode: Mode,
    pub detail_scroll: ListSelection,
    pub detail_len: usize,
    pub commit_detail: Option<CommitDetail>,
}

impl LogScreenState {
    pub fn set_detail_len(&mut self, length: usize) {
        self.detail_len = length;
    }
}

#[derive(Debug, PartialEq, Default)]
pub enum Mode {
    #[default]
    List,
    Detail,
}

#[derive(Debug, PartialEq, Default)]
pub enum FileScreenFocus {
    #[default]
    Left,
    RightTop,
    RightBottom,
}

#[derive(Debug, Default)]
pub struct FileScreenState {
    pub selection: ListSelection,
    pub focus: FileScreenFocus,
    pub file_select: ListSelection,
    pub unstaged_diff_scroll: usize,
    pub staged_diff_scroll: usize,
    pub unstaged_diff_file: Vec<DiffFile>,
    pub staged_diff_file: Vec<DiffFile>,
}

#[derive(Debug, Default)]
pub struct BranchScreenState {
    pub selection: ListSelection,
    pub focus: Focus,
    pub detail_scroll: usize,
}

#[derive(Debug, Default)]
pub struct StashScreenState {
    pub selection: ListSelection,
    pub focus: Focus,
    pub detail_scroll: usize,
}

// Dialog State
#[derive(Debug, Default)]
pub struct CommandDialogState {}
#[derive(Debug, Default)]
pub struct CommitDialogState {}
#[derive(Debug, Default)]
pub struct BranchDialogState {}
#[derive(Debug, Default)]
pub struct ProgressDialogState {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLog {
    pub text: String,
    pub kind: OperationLogKind,
}

impl OperationLog {
    pub fn new(text: impl Into<String>, kind: OperationLogKind) -> Self {
        Self {
            text: text.into(),
            kind,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn kind(&self) -> OperationLogKind {
        self.kind
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Log,
    File,
    Branch,
    Stash,
}

#[derive(Debug)]
pub enum Dialog {
    CommandPalette(CommandDialogState),
    Commit(CommitDialogState),
    BranchCreate(BranchDialogState),
    Progress(ProgressDialogState),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationLogKind {
    Normal,
    Error,
    Alert,
}

/// StatBar表示用の行モデル
#[derive(Debug)]
pub struct StatLine {
    pub file_name: String,
    pub name_padding: usize,
    pub changes_padding: usize,
    pub add: usize,
    pub del: usize,
    pub total: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_selection_empty() {
        let mut sel = ListSelection::default();
        assert_eq!(sel.selected_index, 0);

        sel.select_next(0);
        assert_eq!(sel.selected_index, 0);

        sel.select_prev();
        assert_eq!(sel.selected_index, 0);

        sel.clamp(0);
        assert_eq!(sel.selected_index, 0);
    }

    #[test]
    fn test_list_selection_navigation() {
        let mut sel = ListSelection::default();
        let count = 3;

        sel.select_next(count);
        assert_eq!(sel.selected_index, 1);

        sel.select_next(count);
        assert_eq!(sel.selected_index, 2);

        // 境界値：末尾以上には進まない
        sel.select_next(count);
        assert_eq!(sel.selected_index, 2);

        sel.select_prev();
        assert_eq!(sel.selected_index, 1);

        sel.select_prev();
        assert_eq!(sel.selected_index, 0);

        // 境界値：0未満には戻らない
        sel.select_prev();
        assert_eq!(sel.selected_index, 0);
    }

    #[test]
    fn test_list_selection_clamp() {
        let mut sel = ListSelection {
            selected_index: 5,
            scroll_offset: 2,
        };

        // アイテム数が縮小した場合に末尾インデックスへ調整される
        sel.clamp(3);
        assert_eq!(sel.selected_index, 2);

        // アイテム数が0になった場合
        sel.clamp(0);
        assert_eq!(sel.selected_index, 0);
        assert_eq!(sel.scroll_offset, 0);
    }

    #[test]
    fn test_operation_log() {
        let mut state = UiState::default();
        assert!(state.operation_log.is_empty());

        state.add_log("Command executed", OperationLogKind::Normal);
        assert_eq!(state.operation_log.len(), 1);
        assert_eq!(state.operation_log[0].text(), "Command executed");
        assert_eq!(state.operation_log[0].kind(), OperationLogKind::Normal);
    }
}
