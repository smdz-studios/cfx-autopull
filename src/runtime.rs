use crate::{config::Config, deploy::{self, Mode}};
use eframe::egui;
use std::{collections::{VecDeque, HashMap}, sync::{Arc, Condvar, Mutex}, time::{Duration, Instant}};

struct State {
    config: Config,
    password: String,
    pending: Option<Mode>,
    busy: bool,
    shutdown: bool,
    offline: bool,
    next: Instant,
    logs: VecDeque<crate::log_view::Entry>,
    reports: HashMap<String, deploy::Report>,
    stats: deploy::Statistics,
}

pub struct Runtime {
    shared: Arc<(Mutex<State>, Condvar)>,
    worker: Option<std::thread::JoinHandle<()>>,
}

fn push(logs: &mut VecDeque<crate::log_view::Entry>, message: String) {
    if logs.len() >= 500 { logs.pop_front(); }
    logs.push_back(crate::log_view::Entry::new(message));
}

impl Runtime {
    pub fn new(config: Config, password: String, ctx: egui::Context) -> Self {
        let shared = Arc::new((Mutex::new(State {
            config, password, pending: None, busy: false, shutdown: false, offline: false,
            next: Instant::now() + Duration::from_secs(2), logs: VecDeque::new(), reports: HashMap::new(), stats: deploy::Statistics::default(),
        }), Condvar::new()));
        let worker = Arc::clone(&shared);
        let handle = std::thread::spawn(move || {
            let (lock, wake) = &*worker;
            loop {
                let (config, password, mode, manual, cached) = {
                    let mut state = lock.lock().unwrap();
                    loop {
                        if state.shutdown { return; }
                        let manual = state.pending.is_some();
                        let mode = state.pending.take().or_else(|| {
                            (state.config.automatic && Instant::now() >= state.next).then_some(Mode::Sync)
                        });
                        if let Some(mode) = mode {
                            state.busy = true;
                            if manual || !state.config.quiet_logs { push(&mut state.logs, "[INFO] Operation started".into()); }
                            break (state.config.clone(), state.password.clone(), mode, manual, state.reports.clone());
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
                let online = crate::desktop::online();
                let stats = if online {
                    let quiet = config.quiet_logs && !manual;
                    deploy::run(config, password, mode, &cached, |message| {
                        if quiet && message.starts_with("[GIT] ") && message.ends_with(": up to date") { return; }
                        let mut state = lock.lock().unwrap();
                        push(&mut state.logs, message);
                    }, |path, report| {
                        let mut state = lock.lock().unwrap();
                        state.reports.insert(path, report);
                    })
                } else {
                    let mut state = lock.lock().unwrap();
                    if !state.offline { push(&mut state.logs, "[WARN] Windows reports no network connection; Git checks paused".into()); }
                    deploy::Statistics::default()
                };
                {
                    let mut state = lock.lock().unwrap();
                    state.stats.merge(stats);
                    state.busy = false;
                    if online && state.offline { push(&mut state.logs, "[INFO] Network connection restored".into()); }
                    state.offline = !online;
                    state.next = Instant::now() + Duration::from_secs(if online { state.config.interval.clamp(5, 3600) } else { 30 });
                    if manual || !state.config.quiet_logs { push(&mut state.logs, "[INFO] Operation ended".into()); }
                }
                ctx.request_repaint();
            }
        });
        Self { shared, worker: Some(handle) }
    }

    pub fn configure(&self, config: &Config, password: &str) {
        let (lock, wake) = &*self.shared;
        let mut state = lock.lock().unwrap();
        if !state.config.automatic && config.automatic {
            state.next = Instant::now();
        } else if state.config.interval != config.interval {
            state.next = Instant::now() + Duration::from_secs(config.interval.clamp(5, 3600));
        }
        state.reports.retain(|path, _| config.repositories.iter().any(|repo| &repo.path == path));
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

    pub fn statistics(&self) -> deploy::Statistics { self.shared.0.lock().unwrap().stats }

    pub fn offline(&self) -> bool { self.shared.0.lock().unwrap().offline }

    pub fn reports(&self) -> HashMap<String, deploy::Report> { self.shared.0.lock().unwrap().reports.clone() }

    pub fn drain(&self) -> Vec<crate::log_view::Entry> {
        self.shared.0.lock().unwrap().logs.drain(..).collect()
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.begin_shutdown();
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_worker_runs_without_ui_frames() {
        let config = Config { automatic: true, quiet_logs: false, ..Config::default() };
        let runtime = Runtime::new(config, String::new(), egui::Context::default());
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut completed = false;
        while Instant::now() < deadline {
            if runtime.drain().iter().any(|line| line.message == "[INFO] Operation ended") {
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
        assert!(logs.iter().any(|line| line.message == "[INFO] Operation ended"));
    }
}
