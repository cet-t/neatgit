//! 操作履歴の表示画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    widgets::{Block, BorderType, List, ListItem, ListState},
};

use crate::{
    app::Application,
    ui::model::{OperationLog, OperationLogKind},
};

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Operation Log ");

    let cnt = app.app_state.ui_state.operation_log.len();
    let log_list = List::new(create_log_list(&app.app_state.ui_state.operation_log)).block(block);
    let mut list_state = ListState::default();
    list_state.select(if cnt > 0 { Some(cnt - 1) } else { Some(0) });

    frame.render_stateful_widget(log_list, area, &mut list_state);
}

fn create_log_list<'a>(list: &'a [OperationLog]) -> Vec<ListItem<'a>> {
    list.iter().map(create_log_item).collect()
}

fn create_log_item<'a>(log: &'a OperationLog) -> ListItem<'a> {
    match log.kind() {
        OperationLogKind::Normal => ListItem::new(format!("- {}", log.text())).white(),
        OperationLogKind::Error => ListItem::new(format!("- {}", log.text())).red(),
        OperationLogKind::Alert => ListItem::new(format!("- {}", log.text())).yellow(),
    }
}
