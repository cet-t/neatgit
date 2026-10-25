//! イベントのポーリングとMessageの発信

use std::{
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant},
};

use crossterm::event;

use crate::message::Message;

const SPINNER_TICK_RATE: Duration = Duration::from_millis(100);

/// イベントポーリングをスタート
pub fn start_event_polling(tick_rate: u64, sender: Sender<Message>) {
    let tick_rate = Duration::from_millis(tick_rate);
    thread::spawn(move || {
        // 別スレッドでの処理
        let mut last_tick = Instant::now();
        let mut spinner_last_tick = Instant::now();
        loop {
            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or(Duration::ZERO);
            match event::poll(timeout) {
                Ok(result) => {
                    if result {
                        let msg = match event::read() {
                            Ok(event) => Message::TerminalEvent(event),
                            Err(e) => Message::Error(e.into()),
                        };
                        if sender.send(msg).is_err() {
                            break;
                        }
                    };
                }
                Err(e) => {
                    if sender.send(Message::Error(e.into())).is_err() {
                        break;
                    }
                }
            };
            last_tick = Instant::now();

            // スピナーアニメのMessage::Tickを送信する
            if spinner_last_tick.elapsed() >= SPINNER_TICK_RATE {
                if sender.send(Message::Tick).is_err() {
                    break;
                }
                spinner_last_tick = Instant::now();
            }
        }
    });
}
