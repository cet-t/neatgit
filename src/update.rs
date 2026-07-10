// eventを受けてAppを更新するモジュール

use std::process::Command;

use color_eyre::eyre::Result;
use crossterm::event::{Event, KeyCode};

use crate::{app::{App, Mode, Screen}, event::EventHandler, git::parser::exec_status};


pub fn update(app: &mut App, event_handler: &EventHandler) -> Result<()> {
    match event_handler.next()? {
       Event::Key(e) => {
           match app.mode {
               // コマンドモード
               Mode::Command => {
                   match e.code {
                       KeyCode::Esc => {
                           app.mode = Mode::Normal;
                           app.input_command.clear();
                       },
                       KeyCode::Backspace => {
                           app.input_command.pop();
                       },
                       KeyCode::Char(v) => app.input_command.push(v),
                       KeyCode::Enter => {
                         let _ = Command::new("git").args(["fetch"]).output()?;
                       }
                       _ => {}
                   }
               },
               // ノーマルモード
               Mode::Normal => {
                   match e.code {
                       KeyCode::Char('q') => app.is_quit = true,
                       KeyCode::Char('1') => app.screen = Screen::Log,
                       KeyCode::Char('2') => app.screen = Screen::File,
                       KeyCode::Char('3') => app.screen = Screen::Branch,
                       KeyCode::Char(':') => app.mode = Mode::Command,
                       KeyCode::Esc => app.mode = Mode::Normal,
                       KeyCode::Char('s') => {let _ = exec_status(); ()},
                       _ => {}
                   }
               },
           }
       },
       _ => {},
    }
    Ok(())
}

fn exec_command(command: String) {

}
