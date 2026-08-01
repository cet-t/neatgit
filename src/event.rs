// イベントのポーリングと発信

use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyEventKind};

use crate::message::Message;

// TODO: EventHandlerを構造体で持つ必要があるか検討する。
#[derive(Debug)]
pub struct EventHandler {
    pub receiver: mpsc::Receiver<Message>,
    pub handler: thread::JoinHandle<()>,
}

impl EventHandler {
    pub fn new(
        tick_rate: u64,
        sender: mpsc::Sender<Message>,
        receiver: mpsc::Receiver<Message>,
    ) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let handler = {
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
            })
        };

        EventHandler { receiver, handler }
    }

    pub fn next(&self) -> Result<Message> {
        let event = self.receiver.recv()?;
        Ok(event)
    }
}

/// イベントポーリングをスタート
pub fn start_event_polling(tick_rate: u64, sender: mpsc::Sender<Message>) {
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
