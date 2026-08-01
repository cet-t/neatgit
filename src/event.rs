//! イベントのポーリングとMessageの発信

use std::{
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyEventKind};

use crate::message::Message;

/// イベントポーリングをスタート
pub fn start_event_polling(tick_rate: u64, sender: Sender<Message>) {
    let tick_rate = Duration::from_millis(tick_rate);
    thread::spawn(move || {
        // 別スレッドでの処理
        let last_tick = Instant::now();
        loop {
            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or(tick_rate);
            if event::poll(timeout).expect("unable to poll for event") {
                match event::read().expect("unable to read event") {
                    Event::Key(e) if e.kind == KeyEventKind::Press => {
                        sender.send(Message::TerminalEvent(Event::Key(e)))
                    }
                    _ => unimplemented!(),
                }
                .expect("failed to send terminal event")
            }
        }
    });
}
