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
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);

    let command_msg = vec![
        Span::styled("Close: ", Style::new().white()),
        Span::styled("ESC ", Style::new().green()),
    ];

    let nomal_msg = vec![
        Span::styled("Quit: ", Style::new().white()),
        Span::styled("q ", Style::new().green()),
        Span::styled("| Command: ", Style::new().white()),
        Span::styled(": ", Style::new().green()),
        Span::styled("| Help: ", Style::new().white()),
        Span::styled("? ", Style::new().green()),
    ];

    let global_message = Line::from(match app.app_state.ui_state.dialog {
        Some(_) => command_msg,
        None => nomal_msg,
    })
    .alignment(Alignment::Right)
    .style(Style::new().on_black());

    let global_guid = Line::from(create_global_guid(app))
        .alignment(Alignment::Left)
        .on_black();

    frame.render_widget(global_guid, left);
    frame.render_widget(global_message, right);
}

fn create_global_guid(_app: &Application) -> Vec<Span<'_>> {
    vec![
        Span::styled("Fetch: ", Style::new().white()),
        Span::styled("F ", Style::new().green()),
        Span::styled("| Pull: ", Style::new().white()),
        Span::styled("L ", Style::new().green()),
        Span::styled("| Push: ", Style::new().white()),
        Span::styled("P ", Style::new().green()),
    ]
}
