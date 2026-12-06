use crate::rcon;
use eframe::egui;
use std::{sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status { Unconfigured, Checking, Connected, Disconnected, InvalidConfiguration, AuthenticationRejected, ServerDisabled }

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unconfigured => "Not configured",
            Self::Checking => "Checking RCON",
            Self::Connected => "RCON connected",
            Self::Disconnected => "RCON unavailable",
            Self::InvalidConfiguration => "Invalid RCON configuration",
            Self::AuthenticationRejected => "RCON authentication rejected",
            Self::ServerDisabled => "RCON disabled on server",
        }
    }
}

pub struct Health {
    pub status: Status,
    generation: u64,
    next: Instant,
    pending: Option<Receiver<(u64, Result<(), String>)>>,
    pub detail: Option<&'static str>,
}

impl Health {
    pub fn new() -> Self {
        Self { status: Status::Unconfigured, generation: 0, next: Instant::now(), pending: None, detail: None }
    }

    pub fn invalidate(&mut self, endpoint: &str, password: &str) {
        self.generation = self.generation.wrapping_add(1);
        self.status = Status::Checking;
        self.detail = None;
        self.check_configuration(endpoint, password);
        self.next = Instant::now() + Duration::from_secs(1);
    }

    fn check_configuration(&mut self, endpoint: &str, password: &str) -> bool {
        match rcon::configuration(endpoint, password) {
            Ok(_) => true,
            Err(error) => {
                self.status = match error {
                    rcon::ConfigError::MissingEndpoint | rcon::ConfigError::MissingPassword => Status::Unconfigured,
                    _ => Status::InvalidConfiguration,
                };
                self.detail = Some(error.label());
                false
            }
        }
    }

    pub fn retry(&mut self, endpoint: &str, password: &str) {
        self.invalidate(endpoint, password);
        self.next = Instant::now();
    }

    pub fn update(&mut self, ctx: &egui::Context, endpoint: &str, password: &str, _busy: bool) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((generation, result)) => {
                    self.pending = None;
                    if generation == self.generation {
                        self.detail = None;
                        self.status = match result {
                            Ok(()) => Status::Connected,
                            Err(e) if e == "RCON authentication rejected" => Status::AuthenticationRejected,
                            Err(e) if e == "RCON disabled on server" => Status::ServerDisabled,
                            Err(_) => Status::Disconnected,
                        };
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
        if !self.check_configuration(endpoint, password) { return; }
        if self.pending.is_some() {
            return;
        }
        if Instant::now() < self.next {
            ctx.request_repaint_after(self.next.saturating_duration_since(Instant::now()));
            return;
        }
        self.status = Status::Checking;
        self.detail = None;
        let (tx, rx) = mpsc::channel();
        let endpoint = endpoint.to_owned();
        let password = password.to_owned();
        let generation = self.generation;
        let ctx = ctx.clone();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let result = rcon::probe(&endpoint, &password);
            let _ = tx.send((generation, result));
            ctx.request_repaint();
        });
    }
}
