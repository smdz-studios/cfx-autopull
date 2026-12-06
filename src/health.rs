use crate::rcon;
use eframe::egui;
use std::{sync::mpsc::{self, Receiver}};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status { Unconfigured, Unverified, Checking, Connected, Disconnected, InvalidConfiguration, AuthenticationRejected, ServerDisabled }

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unconfigured => "Not configured",
            Self::Unverified => "RCON not tested",
            Self::Checking => "Checking RCON",
            Self::Connected => "RCON verified",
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
    requested: bool,
    pending: Option<(u64, Receiver<(u64, Result<(), String>)>)>,
    pub detail: Option<&'static str>,
}

impl Health {
    pub fn new() -> Self {
        Self { status: Status::Unconfigured, generation: 0, requested: true, pending: None, detail: None }
    }

    pub fn invalidate(&mut self, endpoint: &str, password: &str) {
        self.generation = self.generation.wrapping_add(1);
        self.status = Status::Unverified;
        self.detail = None;
        self.requested = false;
        self.check_configuration(endpoint, password);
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
        self.requested = true;
    }

    pub fn update(&mut self, ctx: &egui::Context, endpoint: &str, password: &str, busy: bool) {
        if let Some((pending_generation, rx)) = &self.pending {
            let pending_generation = *pending_generation;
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

                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    if pending_generation == self.generation { self.status = Status::Disconnected; }

                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if !self.check_configuration(endpoint, password) { self.requested = false; return; }
        if self.pending.is_some() || !self.requested { return; }
        if busy { return; }
        self.requested = false;
        self.status = Status::Checking;
        self.detail = None;
        let (tx, rx) = mpsc::channel();
        let endpoint = endpoint.to_owned();
        let password = password.to_owned();
        let generation = self.generation;
        let ctx = ctx.clone();
        self.pending = Some((generation, rx));
        std::thread::spawn(move || {
            let result = rcon::probe(&endpoint, &password);
            let _ = tx.send((generation, result));
            ctx.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::UdpSocket, time::{Duration, Instant}};

    #[test]
    fn checks_once_then_only_on_request() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let endpoint = server.local_addr().unwrap().to_string();
        let ctx = egui::Context::default();
        let mut health = Health::new();
        health.update(&ctx, &endpoint, "test-password", false);
        let mut buffer = [0; 1024];
        let (_, peer) = server.recv_from(&mut buffer).unwrap();
        server.send_to(b"\xff\xff\xff\xffprint sv_maxclients = 48", peer).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while health.status == Status::Checking && Instant::now() < deadline {
            health.update(&ctx, &endpoint, "test-password", false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(health.status == Status::Connected);
        for _ in 0..10 { health.update(&ctx, &endpoint, "test-password", false); }
        assert!(!health.requested && health.pending.is_none());
        health.invalidate(&endpoint, "another-password");
        health.update(&ctx, &endpoint, "another-password", false);
        assert!(health.status == Status::Unverified && health.pending.is_none());
        server.set_read_timeout(Some(Duration::from_millis(150))).unwrap();
        assert!(server.recv_from(&mut buffer).is_err());
        health.retry(&endpoint, "another-password");
        health.update(&ctx, &endpoint, "another-password", false);
        server.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let (len, peer) = server.recv_from(&mut buffer).unwrap();
        assert_eq!(&buffer[4..len], b"rcon another-password sv_maxclients");
        server.send_to(b"\xff\xff\xff\xffprint Invalid password", peer).unwrap();
    }
}
