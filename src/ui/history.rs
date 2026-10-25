//! 操作履歴の表示画面の描画を担当するモジュール

use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Paragraph},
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
    let log_list = Paragraph::new(create_log_list(&app.app_state.ui_state.operation_log))
        .block(block)
        .scroll((if cnt > 5 { (cnt - 4) as u16 } else { 0 }, 0));

    frame.render_widget(log_list, area);
}

fn create_log_list<'a>(list: &'a [OperationLog]) -> Vec<Line<'a>> {
    list.iter().map(create_log_item).collect()
}

fn create_log_item<'a>(log: &'a OperationLog) -> Line<'a> {
    let text = log.text.replace(['\n', '\t'], " "); // ステートペインでは1行で表示する

    match log.kind() {
        OperationLogKind::Normal => Line::from(format!(" - {}", text)).white(),
        OperationLogKind::Error => Line::from(format!(" - {}", text)).red(),
        OperationLogKind::Alert => Line::from(format!(" - {}", text)).yellow(),
    }
}
