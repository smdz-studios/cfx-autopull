use crate::{config::Config, deploy::{self, Mode}};
use eframe::egui;
use std::{collections::VecDeque, sync::{Arc, Condvar, Mutex}, time::{Duration, Instant}};

struct State {
    config: Config,
    password: String,
    pending: Option<Mode>,
    busy: bool,
    shutdown: bool,
    next: Instant,
    logs: VecDeque<String>,
}

pub struct Runtime {
    shared: Arc<(Mutex<State>, Condvar)>,
}

fn push(logs: &mut VecDeque<String>, message: String) {
    if logs.len() >= 500 { logs.pop_front(); }
    logs.push_back(message);
}

impl Runtime {
    pub fn new(config: Config, password: String, ctx: egui::Context) -> Self {
        let shared = Arc::new((Mutex::new(State {
            config, password, pending: None, busy: false, shutdown: false,
            next: Instant::now() + Duration::from_secs(2), logs: VecDeque::new(),
        }), Condvar::new()));
        let worker = Arc::clone(&shared);
        std::thread::spawn(move || {
            let (lock, wake) = &*worker;
            loop {
                let (config, password, mode) = {
                    let mut state = lock.lock().unwrap();
                    loop {
                        if state.shutdown { return; }
                        let mode = state.pending.take().or_else(|| {
                            (state.config.automatic && Instant::now() >= state.next).then_some(Mode::Sync)
                        });
                        if let Some(mode) = mode {
                            state.busy = true;
                            push(&mut state.logs, "[INFO] Operation started".into());
                            break (state.config.clone(), state.password.clone(), mode);
                        }
                        if state.config.automatic {
                            let delay = state.next.saturating_duration_since(Instant::now());
                            state = wake.wait_timeout(state, delay).unwrap().0;
                        } else {
                            state = wake.wait(state).unwrap();
                        }
                    }
                };
                ctx.request_repaint();
                deploy::run(config, password, mode, |message| {
                    let mut state = lock.lock().unwrap();
                    push(&mut state.logs, message);
                });
                {
                    let mut state = lock.lock().unwrap();
                    state.busy = false;
                    state.next = Instant::now() + Duration::from_secs(state.config.interval.clamp(5, 3600));
                    push(&mut state.logs, "[INFO] Operation ended".into());
                }
                ctx.request_repaint();
            }
        });
        Self { shared }
    }

    pub fn configure(&self, config: &Config, password: &str) {
        let (lock, wake) = &*self.shared;
        let mut state = lock.lock().unwrap();
        if !state.config.automatic && config.automatic {
            state.next = Instant::now();
        } else if state.config.interval != config.interval {
            state.next = Instant::now() + Duration::from_secs(config.interval.clamp(5, 3600));
        }
        state.config = config.clone();
        state.password.clear();
        state.password.push_str(password);
        wake.notify_one();
    }

    pub fn request(&self, mode: Mode) -> bool {
        let (lock, wake) = &*self.shared;
        let mut state = lock.lock().unwrap();
        if state.shutdown || state.busy || state.pending.is_some() { return false; }
        state.pending = Some(mode);
        wake.notify_one();
        true
    }

    pub fn begin_shutdown(&self) {
        let (lock, wake) = &*self.shared;
        let mut state = lock.lock().unwrap();
        state.shutdown = true;
        state.pending = None;
        wake.notify_one();
    }

    pub fn busy(&self) -> bool {
        let state = self.shared.0.lock().unwrap();
        state.busy || state.pending.is_some()
    }

    pub fn drain(&self) -> Vec<String> {
        self.shared.0.lock().unwrap().logs.drain(..).collect()
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.begin_shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_worker_runs_without_ui_frames() {
        let config = Config { automatic: true, ..Config::default() };
        let runtime = Runtime::new(config, String::new(), egui::Context::default());
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut completed = false;
        while Instant::now() < deadline {
            if runtime.drain().iter().any(|line| line == "[INFO] Operation ended") {
                completed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(completed);
    }

    #[test]
    fn shutdown_prevents_new_work() {
        let runtime = Runtime::new(Config::default(), String::new(), egui::Context::default());
        runtime.begin_shutdown();
        assert!(!runtime.request(Mode::Sync));
        assert!(!runtime.busy());
    }

    #[test]
    fn idle_worker_accepts_manual_request_without_ui_frames() {
        let runtime = Runtime::new(Config::default(), String::new(), egui::Context::default());
        assert!(!runtime.busy());
        assert!(runtime.request(Mode::Sync));
        let deadline = Instant::now() + Duration::from_secs(5);
        while runtime.busy() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!runtime.busy());
        let logs = runtime.drain();
        assert!(logs.iter().any(|line| line == "[INFO] Operation ended"));
    }
}
