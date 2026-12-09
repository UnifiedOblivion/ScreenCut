//! In-app updates from the public repo's GitHub Releases.
//!
//! Modeled directly on Vellum's updater: a release carries `latest.json` (version, notes, the
//! signed NSIS installer's URL and its minisign signature). ScreenCut checks it 30 seconds after
//! launch and then every six hours: one small HTTPS request, with nothing running in between.
//! When a newer version exists, the tray menu, Settings sub-nav and open windows show an Update
//! control. Updating is two steps: `update_download` fetches the installer and checks its
//! signature (and signed version) against the public key in `tauri.conf.json`; `update_apply`
//! hands over to the passive NSIS installer, which closes ScreenCut, installs, and reopens it on
//! the new version.

use std::cmp::Ordering as CmpOrdering;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const FIRST_CHECK: Duration = Duration::from_secs(30);
const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// A download that stops sending for this long has stalled; the button comes back.
const STALL: Duration = Duration::from_secs(30);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Available {
    pub version: String,
    pub current: String,
    /// The release notes `latest.json` carries.
    pub notes: Option<String>,
}

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub current: String,
    pub available: Option<Available>,
    /// When the last check finished, in Unix milliseconds.
    pub checked_ms: Option<i64>,
    /// Why the last check failed, in plain words for Settings › General › Updates.
    pub error: Option<String>,
    pub checking: bool,
    pub installing: bool,
    /// Set once on the first launch after an update installed: the version now running.
    pub just_updated: Option<String>,
    /// True when running in portable mode (updates are downloaded manually as a portable ZIP).
    pub portable: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    /// 0–100, or None while the size is unknown.
    percent: Option<u8>,
}

#[derive(Serialize, Deserialize)]
struct Marker {
    from: String,
    to: String,
}

static STATUS: Mutex<Option<Status>> = Mutex::new(None);
static PENDING: Mutex<Option<Update>> = Mutex::new(None);
/// The verified installer, kept between download and apply.
static DOWNLOADED: Mutex<Option<(Update, Vec<u8>)>> = Mutex::new(None);
static CHECKING: AtomicBool = AtomicBool::new(false);
static INSTALLING: AtomicBool = AtomicBool::new(false);

fn marker_path() -> PathBuf {
    crate::util::config_dir().join("update-pending.json")
}

/// Semver-aware version comparison (`0.3.10` > `0.3.9`, `0.3.1` > `0.3.1-rc.1`).
/// Strips an optional leading `v` and ignores build metadata after `+`.
#[allow(dead_code)]
pub(crate) fn compare_versions(a: &str, b: &str) -> CmpOrdering {
    fn split(v: &str) -> (&str, Option<&str>) {
        let v = v.trim().strip_prefix('v').unwrap_or(v.trim());
        let v = v.split_once('+').map_or(v, |(core, _)| core);
        match v.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (v, None),
        }
    }
    let (ac, ap) = split(a);
    let (bc, bp) = split(b);
    let a_nums: Vec<u64> = ac.split('.').map(|s| s.parse().unwrap_or(0)).collect();
    let b_nums: Vec<u64> = bc.split('.').map(|s| s.parse().unwrap_or(0)).collect();
    let len = a_nums.len().max(b_nums.len());
    for i in 0..len {
        let an = a_nums.get(i).copied().unwrap_or(0);
        let bn = b_nums.get(i).copied().unwrap_or(0);
        match an.cmp(&bn) {
            CmpOrdering::Equal => {}
            ord => return ord,
        }
    }
    match (ap, bp) {
        (None, None) => CmpOrdering::Equal,
        (None, Some(_)) => CmpOrdering::Greater,
        (Some(_), None) => CmpOrdering::Less,
        (Some(x), Some(y)) => x.cmp(y),
    }
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn with_status<T>(app: &AppHandle, f: impl FnOnce(&mut Status) -> T) -> T {
    let mut g = STATUS.lock();
    let s = g.get_or_insert_with(|| Status {
        current: app.package_info().version.to_string(),
        portable: crate::util::is_portable(),
        ..Default::default()
    });
    f(s)
}

fn publish(app: &AppHandle) {
    let s = with_status(app, |s| {
        s.checking = CHECKING.load(Ordering::Relaxed);
        s.installing = INSTALLING.load(Ordering::Relaxed);
        let mut out = s.clone();
        out.just_updated = None;
        out
    });
    crate::app::update_available_changed(s.available.as_ref().map(|a| a.version.as_str()));
    let _ = app.emit("screencut://update", s);
}

/// Called once from setup: notes an update that just installed, then checks in the background.
pub fn start(app: &AppHandle) -> bool {
    let current = app.package_info().version.to_string();
    let mut updated = false;
    if let Ok(raw) = std::fs::read(marker_path()) {
        let _ = std::fs::remove_file(marker_path());
        if let Ok(m) = serde_json::from_slice::<Marker>(&raw) {
            if m.to == current {
                log::info!("update: now on {current} (was {})", m.from);
                updated = true;
                with_status(app, |s| s.just_updated = Some(current.clone()));
                let msg = format!("Updated to ScreenCut {current}");
                crate::native::post(move || crate::toast::show(&msg, crate::toast::Glyph::Check, 3600));
            } else {
                log::warn!("update: {} did not install; still on {current}", m.to);
            }
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        if updated {
            sweep_installers(&app);
        }
        loop {
            let _ = check(&app).await;
            tokio::time::sleep(EVERY).await;
        }
    });
    updated
}

/// Removes the updater's folders in %TEMP% (`<app>-<version>-updater-*`, one per attempt).
fn sweep_installers(app: &AppHandle) {
    let prefix = format!("{}-", app.package_info().name);
    let Ok(dir) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for e in dir.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with(&prefix) && name.contains("-updater-") && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Plain words for a failed check or download; the full error goes to the log.
fn explain(e: &Error) -> String {
    match e {
        Error::ReleaseNotFound | Error::TargetNotFound(_) | Error::TargetsNotFound(_) => {
            "No signed update manifest is published yet.".into()
        }
        Error::Reqwest(_) | Error::Network(_) => {
            "Couldn't reach GitHub. Check your connection and try again.".into()
        }
        Error::Minisign(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion
        | Error::Base64(_) => {
            "The download's signature didn't match, so it wasn't installed.".into()
        }
        _ => "Something went wrong. Try again later.".into(),
    }
}

fn show_tray(app: &AppHandle, visible: bool) {
    if let Some(t) = app.tray_by_id("tray") {
        let _ = t.set_visible(visible);
    }
}

async fn check(app: &AppHandle) -> Result<Option<Available>, String> {
    if INSTALLING.load(Ordering::Acquire) {
        return Err("An update is installing.".into());
    }
    if CHECKING.swap(true, Ordering::AcqRel) {
        return Err("A check is already running.".into());
    }
    publish(app);
    let h = app.clone();
    let result = async {
        #[allow(unused_mut)]
        let mut builder = app
            .updater_builder()
            .timeout(Duration::from_secs(60))
            // Also reaches the download, which has no overall limit: a stall ends it.
            .configure_client(|b| b.read_timeout(STALL))
            // The installer takes over from here; leave no stale icon in the notification area.
            .on_before_exit(move || {
                show_tray(&h, false);
                log::info!("update: handing over to the installer");
            });
        // Debug-only endpoint override for verifying update flows against a local test server.
        #[cfg(debug_assertions)]
        if let Ok(url_str) = std::env::var("SCREENCUT_TEST_UPDATE_ENDPOINT") {
            if let Ok(url) = url_str.parse() {
                builder = builder.endpoints(vec![url])?;
            }
        }
        let updater = builder.build()?;
        updater.check().await
    }
    .await;
    let out = match result {
        Ok(Some(u)) => {
            let a = Available {
                version: u.version.clone(),
                current: u.current_version.clone(),
                notes: u.body.clone().filter(|b| !b.trim().is_empty()),
            };
            log::info!("update: {} is available (running {})", a.version, a.current);
            *PENDING.lock() = Some(u);
            with_status(app, |s| {
                s.available = Some(a.clone());
                s.error = None;
            });
            Ok(Some(a))
        }
        Ok(None) => {
            *PENDING.lock() = None;
            *DOWNLOADED.lock() = None;
            with_status(app, |s| {
                s.available = None;
                s.error = None;
            });
            Ok(None)
        }
        Err(e) => {
            log::info!("update: check failed: {e}");
            let why = explain(&e);
            // A failed check keeps an update it already found: the installer is still there.
            with_status(app, |s| s.error = Some(why.clone()));
            Err(why)
        }
    };
    with_status(app, |s| s.checked_ms = Some(now_ms()));
    CHECKING.store(false, Ordering::Release);
    publish(app);
    out
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Status {
    with_status(&app, |s| {
        s.checking = CHECKING.load(Ordering::Relaxed);
        s.installing = INSTALLING.load(Ordering::Relaxed);
        let out = s.clone();
        s.just_updated = None;
        out
    })
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Status, String> {
    check(&app).await?;
    Ok(update_status(app))
}

fn stop(app: &AppHandle, why: String) -> Result<(), String> {
    let _ = std::fs::remove_file(marker_path());
    show_tray(app, true);
    INSTALLING.store(false, Ordering::Release);
    publish(app);
    Err(why)
}

fn ready() {
    INSTALLING.store(false, Ordering::Release);
}

/// Step one: downloads the installer and verifies its minisign signature.
#[tauri::command]
pub async fn update_download(app: AppHandle) -> Result<(), String> {
    if crate::util::is_portable() {
        return Err("Portable builds update by replacing ScreenCut.exe from GitHub Releases.".into());
    }
    if crate::record::active() {
        return Err("Stop recording first, then update.".into());
    }
    let Some(update) = PENDING.lock().clone() else {
        return Err("No update is ready. Check again in Settings › General.".into());
    };
    if INSTALLING.swap(true, Ordering::AcqRel) {
        return Err("The update is already downloading.".into());
    }
    publish(&app);
    if DOWNLOADED.lock().as_ref().is_some_and(|(u, _)| u.version == update.version) {
        let _ = app.emit("screencut://update-progress", Progress { percent: Some(100) });
        ready();
        return Ok(());
    }

    let (mut got, mut shown, mut at) = (0u64, None::<u8>, Instant::now());
    let h = app.clone();
    let bytes = update
        .download(
            |n, total| {
                got += n as u64;
                let pct = total.filter(|t| *t > 0).map(|t| ((got * 100) / t).min(100) as u8);
                if pct != shown && (at.elapsed() >= Duration::from_millis(100) || pct == Some(100)) {
                    shown = pct;
                    at = Instant::now();
                    let _ = h.emit("screencut://update-progress", Progress { percent: pct });
                }
            },
            || {},
        )
        .await;
    match bytes {
        Ok(b) => {
            *DOWNLOADED.lock() = Some((update.clone(), b));
            ready();
            Ok(())
        }
        Err(e) => {
            log::warn!("update: download failed: {e}");
            stop(&app, explain(&e))
        }
    }
}

/// Step two: starts the verified passive installer, which closes ScreenCut and reopens it on the
/// new version. Returns only if something stopped that.
#[tauri::command]
pub async fn update_apply(app: AppHandle) -> Result<(), String> {
    if crate::util::is_portable() {
        return Err("Portable builds update by replacing ScreenCut.exe from GitHub Releases.".into());
    }
    let Some((update, bytes)) = DOWNLOADED.lock().take() else {
        return stop(&app, "The download didn't finish. Try again.".into());
    };
    INSTALLING.store(true, Ordering::Release);
    if crate::record::active() {
        *DOWNLOADED.lock() = Some((update, bytes));
        return stop(&app, "ScreenCut is recording, so the update waited. Stop recording and try again.".into());
    }
    let marker = Marker {
        from: update.current_version.clone(),
        to: update.version.clone(),
    };
    let _ = std::fs::write(marker_path(), serde_json::to_vec(&marker).unwrap_or_default());
    if let Err(e) = update.install(&bytes) {
        log::warn!("update: install failed: {e}");
        return stop(&app, explain(&e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_a_missing_release_plainly() {
        assert!(explain(&Error::ReleaseNotFound).contains("No signed update"));
        assert!(explain(&Error::Network("503".into())).starts_with("Couldn't reach GitHub"));
        assert!(explain(&Error::MissingSignedVersion).contains("signature"));
    }

    #[test]
    fn marker_round_trips() {
        let m = Marker { from: "0.1.0".into(), to: "0.1.1".into() };
        let back: Marker = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!((back.from.as_str(), back.to.as_str()), ("0.1.0", "0.1.1"));
    }

    #[test]
    fn compares_versions_numerically_and_handles_prereleases() {
        assert_eq!(compare_versions("0.1.1", "0.1.0"), CmpOrdering::Greater);
        assert_eq!(compare_versions("0.2.10", "0.2.9"), CmpOrdering::Greater);
        assert_eq!(compare_versions("v0.1.1", "0.1.1"), CmpOrdering::Equal);
        assert_eq!(compare_versions("0.1.1", "0.1.1-rc.1"), CmpOrdering::Greater);
        assert_eq!(compare_versions("0.1.1-rc.1", "0.1.1"), CmpOrdering::Less);
    }
}
