use crate::rcon;
use eframe::egui;
use std::{sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status { Unconfigured, Checking, Connected, Disconnected }

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unconfigured => "Not configured",
            Self::Checking => "Checking RCON",
            Self::Connected => "RCON connected",
            Self::Disconnected => "RCON unavailable",
        }
    }
}

pub struct Health {
    pub status: Status,
    generation: u64,
    next: Instant,
    pending: Option<Receiver<(u64, bool)>>,
}

impl Health {
    pub fn new() -> Self {
        Self { status: Status::Unconfigured, generation: 0, next: Instant::now(), pending: None }
    }

    pub fn invalidate(&mut self, endpoint: &str, password: &str) {
        self.generation = self.generation.wrapping_add(1);
        self.status = if rcon::validate(endpoint, password).is_ok() { Status::Checking } else { Status::Unconfigured };
        self.next = Instant::now() + Duration::from_secs(1);
    }

    pub fn update(&mut self, ctx: &egui::Context, endpoint: &str, password: &str, busy: bool) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((generation, connected)) => {
                    self.pending = None;
                    if generation == self.generation {
                        self.status = if connected { Status::Connected } else { Status::Disconnected };
                        self.next = Instant::now() + Duration::from_secs(30);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.status = Status::Disconnected;
                    self.next = Instant::now() + Duration::from_secs(30);
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if rcon::validate(endpoint, password).is_err() {
            self.status = Status::Unconfigured;
            return;
        }
        if self.pending.is_some() {
            return;
        }
        if busy {
            if Instant::now() >= self.next {
                self.status = Status::Checking;
            }
            return;
        }
        if Instant::now() < self.next {
            ctx.request_repaint_after(self.next.saturating_duration_since(Instant::now()));
            return;
        }
        self.status = Status::Checking;
        let (tx, rx) = mpsc::channel();
        let endpoint = endpoint.to_owned();
        let password = password.to_owned();
        let generation = self.generation;
        let ctx = ctx.clone();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let connected = rcon::probe(&endpoint, &password).is_ok();
            let _ = tx.send((generation, connected));
            ctx.request_repaint();
        });
    }
}
