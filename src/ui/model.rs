// UIの状態を保持する構造体
#[derive(Debug)]
pub struct UiState {
    pub creent_screen: Screen,
    pub dialog: Option<Dialog>,
    pub log_screen_state: LogScreenState,
    pub file_screen_state: FileScreenState,
    pub branch_screen_state: BranchScreenState,
    pub stash_screen_state: StashScreenState,
    pub opration_log: Vec<OprationLog>,
}

// Screen State
#[derive(Debug)]
pub struct LogScreenState {}
#[derive(Debug)]
pub struct FileScreenState {}
#[derive(Debug)]
pub struct BranchScreenState {}
#[derive(Debug)]
pub struct StashScreenState {}

// Dialog State
#[derive(Debug)]
pub struct CommandDialogState {}
#[derive(Debug)]
pub struct CommitDialogState {}
#[derive(Debug)]
pub struct BranchDialogState {}
#[derive(Debug)]
pub struct ProgressDialogState {}

#[derive(Debug)]
pub struct OprationLog {
    text: String,
    kind: OprationLogKind,
}

#[derive(Debug)]
pub enum Screen {
    Log,
    File,
    Branch,
    Stash,
}

#[derive(Debug)]
pub enum Dialog {
    CommandPad(CommandDialogState),
    Commit(CommitDialogState),
    BranchCreate(BranchDialogState),
    Progress(ProgressDialogState),
}

#[derive(Debug)]
pub enum OprationLogKind {
    Normal,
    Error,
    Alert,
}
