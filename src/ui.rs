use std::fs::File;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Tabs},
};

use crate::app::{App, Screen};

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
        }).blue()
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

    // 描画
    frame.render_widget(&tab, header);
    frame.render_widget(&main_block, left);
    frame.render_widget(&header_block, right);
    frame.render_widget(&header_block, footer);
}
