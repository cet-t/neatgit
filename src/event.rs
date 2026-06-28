// イベントのポーリングと発信

use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyEventKind};

#[derive(Debug)]
pub struct EventHandler {
    pub sender: mpsc::Sender<Event>,
    pub receiver: mpsc::Receiver<Event>,
    pub handler: thread::JoinHandle<()>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (sender, receiver) = mpsc::channel();
        let handler = {
            let sender = sender.clone();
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
                                sender.send(Event::Key(e))
                            }
                            _ => unimplemented!(),
                        }
                        .expect("failed to send terminal event")
                    }
                }
            })
        };

        EventHandler {
            sender,
            receiver,
            handler,
        }
    }

    pub fn next(&self) -> Result<Event> {
        let event = self.receiver.recv()?;
        Ok(event)
    }
}
