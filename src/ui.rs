use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Tabs},
};

use crate::app::{App, Mode, Screen};

// 描画
pub fn render(frame: &mut Frame, app: &App) {
    // レイアウト設定
    let vertical = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(5),
    ]);
    let horizonal = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]);
    let [header, body, footer] = vertical.areas(frame.area());
    let [left, right] = horizonal.areas(body);

    // header
    let header_block = Block::default()
        .title(Line::from(" header ").left_aligned())
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL);

    let main_block = Block::default()
        .title({
            match app.screen {
                Screen::Log => " Log ",
                Screen::File => " File ",
                Screen::Branch => " Branch ",
            }
        })
        .blue()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL);

    let tab = Tabs::new(vec!["[1] Log", "[2] File", "[3] Branch"])
        .block(
            Block::bordered()
                .title(" MENU ")
                .border_type(BorderType::Rounded),
        )
        .style(Style::default().white())
        .select({
            match app.screen {
                Screen::Log => 0,
                Screen::File => 1,
                Screen::Branch => 2,
            }
        })
        .highlight_style(Style::default().blue())
        .padding(" ", " ")
        .divider("|");

    // Popup Block
    let popup_block = Block::default()
        .title(" Command Pad ")
        .green()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);

    let popup_area = centered_rect(60, 30, frame.area());

    let popup_paragraph = Paragraph::new(format!("> {}", app.input_command)).block(
        Block::default()
            .borders(Borders::NONE)
            .padding(Padding::new(1, 1, 1, 1)),
    );

    // 描画
    frame.render_widget(&tab, header);
    frame.render_widget(&main_block, left);
    frame.render_widget(&header_block, right);
    frame.render_widget(&header_block, footer);

    match app.mode {
        Mode::Command => {
            frame.render_widget(Clear, popup_area);
            frame.render_widget(&popup_block, popup_area);
            frame.render_widget(&popup_paragraph, popup_area);
        }
        _ => {}
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Cut the given rectangle into three vertical pieces
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // Then cut the middle vertical piece into three width-wise pieces
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1] // Return the middle chunk
}
