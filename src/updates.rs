use eframe::egui;
use serde::Deserialize;
use std::{io::Read, sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

pub const RELEASE_PAGE: &str = "https://github.com/smdz-studios/cfx-autopull/releases/latest";
const API: &str = "https://api.github.com/repos/smdz-studios/cfx-autopull/releases/latest";
const INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const MAX_RESPONSE: u64 = 512 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Idle,
    Checking,
    Current,
    Available(String),
    Failed,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

fn version(value: &str) -> Option<(u32, u32, u32)> {
    let value = value.strip_prefix('v').unwrap_or(value);
    let mut parts = value.split('.');
    fn component(value: &str) -> Option<u32> {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) || (value.len() > 1 && value.starts_with('0')) {
            return None;
        }
        value.parse().ok()
    }
    let result = (component(parts.next()?)?, component(parts.next()?)?, component(parts.next()?)?);
    if parts.next().is_some() { return None; }
    Some(result)
}

fn evaluate(release: Release, installed: &str) -> Result<Option<String>, ()> {
    if release.draft || release.prerelease || !release.assets.iter().any(|a| a.name == "CFX-AutoPull-Portable.exe") {
        return Err(());
    }
    let latest = version(&release.tag_name).ok_or(())?;
    let installed = version(installed).ok_or(())?;
    Ok((latest > installed).then(|| format!("{}.{}.{}", latest.0, latest.1, latest.2)))
}

fn fetch() -> Result<Option<String>, ()> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .timeout_connect(Duration::from_secs(5))
        .redirects(0)
        .build();
    let response = agent.get(API)
        .set("User-Agent", concat!("CFX-AutoPull/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .call().map_err(|_| ())?;
    if response.status() != 200 { return Err(()); }
    let mut bytes = Vec::new();
    response.into_reader().take(MAX_RESPONSE + 1).read_to_end(&mut bytes).map_err(|_| ())?;
    if bytes.len() as u64 > MAX_RESPONSE { return Err(()); }
    let release = serde_json::from_slice(&bytes).map_err(|_| ())?;
    evaluate(release, env!("CARGO_PKG_VERSION"))
}

pub struct Checker {
    pub status: Status,
    pending: Option<Receiver<Result<Option<String>, ()>>>,
    next: Instant,
}

impl Checker {
    pub fn new() -> Self {
        Self { status: Status::Idle, pending: None, next: Instant::now() }
    }

    pub fn check(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() { return; }
        self.status = Status::Checking;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        let worker_ctx = ctx.clone();
        if std::thread::Builder::new().name("version-check".into()).spawn(move || {
            let _ = tx.send(fetch());
            worker_ctx.request_repaint();
        }).is_err() {
            self.pending = None;
            self.status = Status::Failed;
            self.next = Instant::now() + INTERVAL;
        }
        ctx.request_repaint();
    }

    pub fn update(&mut self, ctx: &egui::Context, automatic: bool) {
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                self.pending = None;
                self.next = Instant::now() + INTERVAL;
                self.status = match result {
                    Ok(Some(value)) => Status::Available(value),
                    Ok(None) => Status::Current,
                    Err(()) => Status::Failed,
                };
            }
        }
        if automatic && self.pending.is_none() {
            if Instant::now() >= self.next {
                self.check(ctx);
            } else {
                ctx.request_repaint_after(self.next.saturating_duration_since(Instant::now()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> Release {
        Release { tag_name: tag.into(), draft: false, prerelease: false, assets: vec![Asset { name: "CFX-AutoPull-Portable.exe".into() }] }
    }

    #[test]
    fn compares_versions_numerically() {
        assert_eq!(evaluate(release("v0.2.10"), "0.2.9"), Ok(Some("0.2.10".into())));
        assert_eq!(evaluate(release("v0.2.5"), "0.2.5"), Ok(None));
        assert_eq!(evaluate(release("v0.2.4"), "0.2.5"), Ok(None));
        for tag in ["v0.2", "v0.2.6-beta", "v0.02.6", "v0.2.6.1", "v+1.2.3", "v0.2.999999999999"] {
            assert_eq!(evaluate(release(tag), "0.2.5"), Err(()));
        }
    }

    #[test]
    fn excludes_drafts_previews_and_missing_binaries() {
        let mut candidate = release("v0.3.0");
        candidate.draft = true;
        assert_eq!(evaluate(candidate, "0.2.5"), Err(()));
        let mut candidate = release("v0.3.0");
        candidate.prerelease = true;
        assert_eq!(evaluate(candidate, "0.2.5"), Err(()));
        let mut candidate = release("v0.3.0");
        candidate.assets.clear();
        assert_eq!(evaluate(candidate, "0.2.5"), Err(()));
    }
}
