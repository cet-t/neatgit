//! フッター描写用モジュール

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
};

use crate::app::Application;

pub fn render(frame: &mut Frame, app: &Application, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Min(1), Constraint::Length(20)]).areas(area);

    let version = env!("CARGO_PKG_VERSION");
    let version_info = vec![
        Span::from("Donate").blue().underlined(),
        Span::from(" v"),
        Span::from(version),
        Span::from(" "),
    ];
    let version_line = Line::from(version_info).alignment(Alignment::Right);

    let command_msg = vec![
        Span::styled(" Close: ", Style::new().white()),
        Span::styled("ESC ", Style::new().green()),
    ];

    let global_guid = Line::from(match app.app_state.ui_state.dialog {
        Some(_) => command_msg,
        None => create_global_guid(app),
    })
    .alignment(Alignment::Left);

    frame.render_widget(global_guid, left);
    frame.render_widget(version_line, right);
}

fn create_global_guid(_app: &Application) -> Vec<Span<'_>> {
    vec![
        Span::styled(" Reload: ", Style::new().white()),
        Span::styled("R ", Style::new().green()),
        Span::styled("| Fetch: ", Style::new().white()),
        Span::styled("F ", Style::new().green()),
        Span::styled("| Pull: ", Style::new().white()),
        Span::styled("L ", Style::new().green()),
        Span::styled("| Push: ", Style::new().white()),
        Span::styled("P ", Style::new().green()),
        Span::styled("| Command: ", Style::new().white()),
        Span::styled(": ", Style::new().green()),
        Span::styled("| Help: ", Style::new().white()),
        Span::styled("? ", Style::new().green()),
        Span::styled("| Quit: ", Style::new().white()),
        Span::styled("q ", Style::new().green()),
    ]
}
