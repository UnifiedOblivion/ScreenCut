//! Captures on disk. Each capture gets a folder in %LOCALAPPDATA%\ScreenCut\captures\<id> with:
//!   original.png   the pixels as captured (the editor always starts from these)
//!   <name>.png     the current image: the original, or the latest applied edit
//!   <name>.jpg     the same as JPEG, when Settings → File format is JPG (what a drag carries)
//!   thumb.png      a small copy for History
//!   doc.json       the editor's annotations, so edits stay adjustable when reopened
//!   meta.json      name, size, where it was taken and, for a recording, the video's path
//! With "Save to folder" on, the current image is also written to the user's folder and kept in
//! step with edits. Pixels are encoded off the native thread; the big buffer is dropped once
//! written. History lists these folders; they are swept after Settings → History's days.

use crate::capture::{self, Image, Rect};
use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub id: u64,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub doc: Option<String>,
    pub edited: bool,
    pub saved: Option<String>,
}

/// What meta.json holds.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Meta {
    pub name: String,
    pub rect: [i32; 4],
    pub w: u32,
    pub h: u32,
    /// "png" or "jpg": the file a drag or a save carries.
    pub ext: String,
    pub saved: Option<PathBuf>,
    /// When "Keep original when edited" is on, edits go to a sibling file so `saved` stays untouched.
    pub saved_edited: Option<PathBuf>,
    /// A screen recording's file; the capture's images are its first frame.
    pub video: Option<PathBuf>,
    pub duration_ms: u64,
    pub edited: bool,
}

pub struct Cap {
    pub id: u64,
    pub name: String,
    pub dir: PathBuf,
    pub rect: Rect,
    pub w: u32,
    pub h: u32,
    pub edited: bool,
    pub doc: Option<String>,
    pub saved: Option<PathBuf>,
    pub saved_edited: Option<PathBuf>,
    pub ext: String,
    pub video: Option<PathBuf>,
    pub duration_ms: u64,
    ready: Arc<(Mutex<bool>, Condvar)>,
}

impl Cap {
    pub fn current(&self) -> PathBuf {
        self.dir.join(format!("{}.png", self.name))
    }
    pub fn original(&self) -> PathBuf {
        self.dir.join("original.png")
    }
    /// The working copy in the chosen format.
    pub fn current_file(&self) -> PathBuf {
        if self.ext == "jpg" {
            self.dir.join(format!("{}.jpg", self.name))
        } else {
            self.current()
        }
    }
    /// The file a drag carries: a recording's video; else the saved copy when there is one (its
    /// name is the one the user will see in their folder), otherwise the working copy.
    pub fn drag_path(&self) -> PathBuf {
        if let Some(v) = self.video.clone().filter(|p| p.exists()) {
            return v;
        }
        if self.edited {
            if let Some(e) = self.saved_edited.clone().filter(|p| p.exists()) {
                return e;
            }
        }
        self.saved.clone().filter(|p| p.exists()).unwrap_or_else(|| self.current_file())
    }
    pub fn info(&self) -> Info {
        let saved = if self.edited { self.saved_edited.as_ref().or(self.saved.as_ref()) } else { self.saved.as_ref() };
        Info {
            id: self.id,
            name: self.name.clone(),
            width: self.w,
            height: self.h,
            doc: self.doc.clone(),
            edited: self.edited,
            saved: saved.map(|p| p.to_string_lossy().into_owned()),
        }
    }
    fn meta(&self) -> Meta {
        Meta {
            name: self.name.clone(),
            rect: [self.rect.l, self.rect.t, self.rect.r, self.rect.b],
            w: self.w,
            h: self.h,
            ext: self.ext.clone(),
            saved: self.saved.clone(),
            saved_edited: self.saved_edited.clone(),
            video: self.video.clone(),
            duration_ms: self.duration_ms,
            edited: self.edited,
        }
    }
    fn write_meta(&self) {
        if let Ok(t) = serde_json::to_string(&self.meta()) {
            let _ = std::fs::write(self.dir.join("meta.json"), t);
        }
    }
    /// Blocks until the files are written (only ever waits on a drag that starts within a few
    /// hundred milliseconds of the capture).
    pub fn wait_ready(&self) {
        let (m, cv) = &*self.ready;
        let mut done = m.lock();
        while !*done {
            cv.wait(&mut done);
        }
    }
}

static CAPS: Mutex<Option<HashMap<u64, Cap>>> = Mutex::new(None);
static LAST: Mutex<Option<u64>> = Mutex::new(None);

pub fn with<R>(id: u64, f: impl FnOnce(&mut Cap) -> R) -> Option<R> {
    let mut g = CAPS.lock();
    let map = g.get_or_insert_with(HashMap::new);
    if !map.contains_key(&id) {
        // A capture from an earlier session, opened from History.
        if let Some(c) = from_disk(id) {
            map.insert(id, c);
        }
    }
    map.get_mut(&id).map(f)
}

pub fn last() -> Option<u64> {
    *LAST.lock()
}

pub fn last_rect() -> Option<Rect> {
    let id = last()?;
    with(id, |c| c.rect)
}

/// The file name for a capture taken now, from Settings → File names.
pub fn file_name(pattern: &str, w: u32, h: u32) -> String {
    let now = chrono::Local::now();
    let s = pattern
        .replace("{date}", &now.format("%Y-%m-%d").to_string())
        .replace("{time}", &now.format("%H.%M.%S").to_string())
        .replace("{size}", &format!("{w}x{h}"));
    let clean: String = s.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { '-' } else { c }).collect();
    let clean = clean.trim().trim_end_matches('.').to_string();
    if clean.is_empty() {
        file_name(crate::settings::DEFAULT_NAME, w, h)
    } else {
        clean.chars().take(120).collect()
    }
}

fn new_id(map: &HashMap<u64, Cap>) -> u64 {
    let mut id = chrono::Local::now().timestamp_millis() as u64;
    while map.contains_key(&id) || crate::util::cache_dir().join(id.to_string()).exists() {
        id += 1;
    }
    id
}

/// Two captures with the same name get a counter rather than overwriting each other.
fn unique_name(map: &HashMap<u64, Cap>, name: &str, folder: Option<&Path>, ext: &str) -> String {
    let mut unique = name.to_string();
    let mut n = 2;
    while map.values().any(|c| c.name == unique) || folder.map(|d| d.join(format!("{unique}.{ext}")).exists()).unwrap_or(false) {
        unique = format!("{name} ({n})");
        n += 1;
    }
    unique
}

/// Registers a capture and starts writing it. `then` runs on the writer thread with the PNG
/// bytes once everything is on disk.
pub fn add(img: Arc<Image>, rect: Rect, save_to: Option<PathBuf>, then: impl FnOnce(u64, Vec<u8>) + Send + 'static) -> u64 {
    let s = crate::settings::get();
    let ext = s.format.clone();
    let quality = s.jpg_quality;
    let name = file_name(&s.name_pattern, img.w, img.h);
    let mut g = CAPS.lock();
    let map = g.get_or_insert_with(HashMap::new);
    let id = new_id(map);
    let dir = crate::util::cache_dir().join(id.to_string());
    let _ = std::fs::create_dir_all(&dir);
    let unique = unique_name(map, &name, save_to.as_deref(), &ext);
    let ready = Arc::new((Mutex::new(false), Condvar::new()));
    let saved = save_to.as_ref().map(|d| d.join(format!("{unique}.{ext}")));
    let cap = Cap {
        id,
        name: unique.clone(),
        dir: dir.clone(),
        rect,
        w: img.w,
        h: img.h,
        edited: false,
        doc: None,
        saved: saved.clone(),
        saved_edited: None,
        ext: ext.clone(),
        video: None,
        duration_ms: 0,
        ready: ready.clone(),
    };
    cap.write_meta();
    map.insert(id, cap);
    *LAST.lock() = Some(id);
    drop(g);

    std::thread::Builder::new()
        .name("screencut-write".into())
        .spawn(move || {
            let t0 = crate::util::now_ms();
            let png = capture::encode_png(&img);
            let t1 = crate::util::now_ms();
            let _ = std::fs::write(dir.join("original.png"), &png);
            let _ = std::fs::write(dir.join(format!("{unique}.png")), &png);
            let jpg = (ext == "jpg").then(|| capture::encode_jpg(&img, quality));
            if let Some(j) = &jpg {
                let _ = std::fs::write(dir.join(format!("{unique}.jpg")), j);
            }
            write_thumb(&dir, &img);
            drop(img);
            if let Some(s) = &saved {
                if let Some(parent) = s.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Err(e) = std::fs::write(s, jpg.as_deref().unwrap_or(&png)) {
                    log::error!("save to folder: {e}");
                }
            }
            log::info!("store: encoded {} KB in {:.0} ms, written in {:.0} ms", png.len() / 1024, t1 - t0, crate::util::now_ms() - t1);
            let (m, cv) = &*ready;
            *m.lock() = true;
            cv.notify_all();
            then(id, png);
        })
        .ok();
    id
}

/// Registers a finished screen recording: `first` is its first frame (the thumbnail and History
/// show it), `video` the file already written to the recordings folder.
pub fn add_video(first: &Image, rect: Rect, video: PathBuf, duration_ms: u64) -> u64 {
    let name = video.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Recording".into());
    let mut g = CAPS.lock();
    let map = g.get_or_insert_with(HashMap::new);
    let id = new_id(map);
    let dir = crate::util::cache_dir().join(id.to_string());
    let _ = std::fs::create_dir_all(&dir);
    let png = capture::encode_png(first);
    let _ = std::fs::write(dir.join("original.png"), &png);
    let _ = std::fs::write(dir.join(format!("{name}.png")), &png);
    write_thumb(&dir, first);
    let cap = Cap {
        id,
        name,
        dir,
        rect,
        w: first.w,
        h: first.h,
        edited: false,
        doc: None,
        saved: None,
        saved_edited: None,
        ext: "png".into(),
        video: Some(video),
        duration_ms,
        ready: Arc::new((Mutex::new(true), Condvar::new())),
    };
    cap.write_meta();
    map.insert(id, cap);
    *LAST.lock() = Some(id);
    id
}

/// History's small copy: at most 480 × 300.
fn write_thumb(dir: &Path, img: &Image) {
    let t = capture::downscale(img, 480, 300);
    let _ = std::fs::write(dir.join("thumb.png"), capture::encode_png(&t));
}

/// Sibling path for an edited copy alongside `orig`, e.g. `Shot.png` -> `Shot (edited).png`.
fn edited_path(orig: &Path, ext: &str) -> PathBuf {
    let parent = orig.parent().unwrap_or_else(|| Path::new("."));
    let stem = orig.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "ScreenCut capture".into());
    let mut cand = parent.join(format!("{stem} (edited).{ext}"));
    let mut n = 2;
    while cand.exists() {
        cand = parent.join(format!("{stem} (edited {n}).{ext}"));
        n += 1;
    }
    cand
}

/// Applies an edit from the editor: writes the new current image (and the saved copy, either in
/// place or alongside the untouched original when "Keep original when edited" is enabled) and
/// keeps the annotation document for the next time the editor opens.
pub fn apply_edit(id: u64, doc: Option<String>, png: &[u8]) -> Result<Image, String> {
    let img = capture::decode_png(png).ok_or("the edited image could not be read")?;
    let s = crate::settings::get();
    let keep_original = s.keep_original;
    let (current, out_saved, dir, ext, name) = with(id, |c| {
        c.w = img.w;
        c.h = img.h;
        c.edited = true;
        if doc.is_some() {
            c.doc = doc.clone();
        }
        let target = if keep_original {
            if let Some(ep) = c.saved_edited.clone() {
                Some(ep)
            } else if let Some(orig) = c.saved.as_ref() {
                let ep = edited_path(orig, &c.ext);
                c.saved_edited = Some(ep.clone());
                Some(ep)
            } else {
                None
            }
        } else {
            c.saved_edited.clone().or_else(|| c.saved.clone())
        };
        c.write_meta();
        (c.current(), target, c.dir.clone(), c.ext.clone(), c.name.clone())
    })
    .ok_or("that capture is no longer open")?;
    std::fs::write(&current, png).map_err(|e| e.to_string())?;
    let jpg = (ext == "jpg").then(|| capture::encode_jpg(&img, s.jpg_quality));
    if let Some(j) = &jpg {
        let _ = std::fs::write(dir.join(format!("{name}.jpg")), j);
    }
    write_thumb(&dir, &img);
    if let Some(d) = &doc {
        let _ = std::fs::write(dir.join("doc.json"), d);
    }
    if let Some(dest) = out_saved {
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(dest, jpg.as_deref().unwrap_or(png));
    }
    Ok(img)
}

/// Copies the current image into a folder under its own name; returns the new path. When
/// "Keep original when edited" is on and the capture has been edited, keeps the untouched original
/// file alongside the "(edited)" copy.
pub fn save_copy(id: u64, folder: &Path) -> Option<PathBuf> {
    let s = crate::settings::get();
    let (orig_png, src, name, saved, saved_edited, ext, edited) = with(id, |c| {
        c.wait_ready();
        (c.original(), c.current_file(), c.name.clone(), c.saved.clone(), c.saved_edited.clone(), c.ext.clone(), c.edited)
    })?;
    if edited {
        if let Some(ep) = saved_edited.filter(|p| p.exists() && p.parent() == Some(folder)) {
            return Some(ep);
        }
    }
    if (!s.keep_original || !edited) && saved.as_ref().is_some_and(|p| p.exists() && p.parent() == Some(folder)) {
        return saved;
    }
    let _ = std::fs::create_dir_all(folder);
    if s.keep_original && edited {
        let orig_dst = match saved.filter(|p| p.exists() && p.parent() == Some(folder)) {
            Some(p) => p,
            None => {
                let dst = folder.join(format!("{name}.{ext}"));
                if !dst.exists() {
                    if ext == "jpg" {
                        let bytes = std::fs::read(&orig_png).ok()?;
                        let img = capture::decode_png(&bytes)?;
                        let jpg = capture::encode_jpg(&img, s.jpg_quality);
                        std::fs::write(&dst, jpg).ok()?;
                    } else {
                        std::fs::copy(&orig_png, &dst).ok()?;
                    }
                }
                dst
            }
        };
        let edit_dst = edited_path(&orig_dst, &ext);
        std::fs::copy(&src, &edit_dst).ok()?;
        with(id, |c| {
            c.saved = Some(orig_dst);
            c.saved_edited = Some(edit_dst.clone());
            c.write_meta();
        });
        return Some(edit_dst);
    }
    let dst = folder.join(format!("{name}.{ext}"));
    std::fs::copy(&src, &dst).ok()?;
    with(id, |c| {
        c.saved = Some(dst.clone());
        c.write_meta();
    });
    Some(dst)
}

pub fn forget(id: u64) {
    // The folder stays for History until the sweep.
    let _ = id;
}

/// Reads a capture back from its folder (one from an earlier session).
fn from_disk(id: u64) -> Option<Cap> {
    let dir = crate::util::cache_dir().join(id.to_string());
    if !dir.join("original.png").exists() {
        return None;
    }
    let meta: Meta = std::fs::read_to_string(dir.join("meta.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| legacy_meta(&dir));
    let doc = std::fs::read_to_string(dir.join("doc.json")).ok();
    Some(Cap {
        id,
        name: meta.name,
        dir,
        rect: Rect { l: meta.rect[0], t: meta.rect[1], r: meta.rect[2], b: meta.rect[3] },
        w: meta.w,
        h: meta.h,
        edited: meta.edited,
        doc,
        saved: meta.saved,
        saved_edited: meta.saved_edited,
        ext: if meta.ext.is_empty() { "png".into() } else { meta.ext },
        video: meta.video,
        duration_ms: meta.duration_ms,
        ready: Arc::new((Mutex::new(true), Condvar::new())),
    })
}

/// A folder written before meta.json existed: the name is the other PNG's, the size the image's.
fn legacy_meta(dir: &Path) -> Meta {
    let name = std::fs::read_dir(dir)
        .ok()
        .and_then(|rd| {
            rd.flatten().find_map(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                (n.ends_with(".png") && n != "original.png" && n != "thumb.png").then(|| n.trim_end_matches(".png").to_string())
            })
        })
        .unwrap_or_else(|| "ScreenCut capture".into());
    let (w, h) = std::fs::File::open(dir.join("original.png"))
        .ok()
        .and_then(|f| png::Decoder::new(std::io::BufReader::new(f)).read_info().ok().map(|r| (r.info().width, r.info().height)))
        .unwrap_or((0, 0));
    Meta { name, rect: [0, 0, w as i32, h as i32], w, h, ext: "png".into(), ..Default::default() }
}

/// One History entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub w: u32,
    pub h: u32,
    /// "png", "jpg", or for a recording "mp4" or "gif".
    pub ext: String,
    pub video: bool,
    pub duration_ms: u64,
    pub edited: bool,
    pub saved: bool,
}

/// Every capture still on disk, newest first.
pub fn list() -> Vec<Entry> {
    let base = crate::util::cache_dir();
    let Ok(rd) = std::fs::read_dir(&base) else { return Vec::new() };
    let mut ids: Vec<u64> = rd.flatten().filter(|e| e.path().join("original.png").exists()).filter_map(|e| e.file_name().to_str()?.parse().ok()).collect();
    ids.sort_by(|a, b| b.cmp(a));
    // Snapshot in-session captures once instead of locking CAPS per directory entry.
    let live: HashMap<u64, Meta> = CAPS
        .lock()
        .as_ref()
        .map(|m| m.iter().map(|(&id, c)| (id, c.meta())).collect())
        .unwrap_or_default();
    ids.into_iter()
        .filter_map(|id| {
            // In-session captures are current in memory; older ones come from meta.json, without
            // loading them into the session.
            let meta = match live.get(&id) {
                Some(m) => m.clone(),
                None => {
                    let dir = base.join(id.to_string());
                    std::fs::read_to_string(dir.join("meta.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| legacy_meta(&dir))
                }
            };
            let video = meta.video.as_ref().filter(|v| v.exists());
            Some(Entry {
                id,
                name: meta.name,
                w: meta.w,
                h: meta.h,
                ext: video.and_then(|v| v.extension()).map(|e| e.to_string_lossy().to_lowercase()).unwrap_or(meta.ext),
                video: video.is_some(),
                duration_ms: meta.duration_ms,
                edited: meta.edited,
                saved: meta.saved.as_ref().is_some_and(|s| s.exists()) || meta.saved_edited.as_ref().is_some_and(|s| s.exists()),
            })
        })
        .collect()
}

/// History's small image for a capture (made from the current image if it is missing).
pub fn thumb_png(id: u64) -> Option<Vec<u8>> {
    let dir = crate::util::cache_dir().join(id.to_string());
    if let Ok(b) = std::fs::read(dir.join("thumb.png")) {
        return Some(b);
    }
    let img = load_current(id)?;
    write_thumb(&dir, &img);
    std::fs::read(dir.join("thumb.png")).ok()
}

/// Removes a capture from History. A copy saved to the user's folder, or a recording, stays.
pub fn delete(id: u64) {
    CAPS.lock().as_mut().map(|m| m.remove(&id));
    let mut last = LAST.lock();
    if *last == Some(id) {
        *last = None;
    }
    let _ = std::fs::remove_dir_all(crate::util::cache_dir().join(id.to_string()));
}

/// Empties History, except captures still on screen as a thumbnail or open in the editor.
pub fn clear(keep: &[u64]) {
    for e in list() {
        if !keep.contains(&e.id) {
            delete(e.id);
        }
    }
}

/// Removes working folders older than History's days, or beyond the newest 500.
pub fn sweep() {
    let days = crate::settings::get().history_days.max(1) as u64;
    let Ok(rd) = std::fs::read_dir(crate::util::cache_dir()) else { return };
    let mut dirs: Vec<(u64, PathBuf)> = rd.flatten().filter_map(|e| Some((e.file_name().to_str()?.parse().ok()?, e.path()))).collect();
    dirs.sort_by(|a, b| b.0.cmp(&a.0));
    let cutoff = (chrono::Local::now().timestamp_millis() as u64).saturating_sub(days * 24 * 3600 * 1000);
    for (i, (id, p)) in dirs.into_iter().enumerate() {
        if i >= 500 || id < cutoff {
            let _ = std::fs::remove_dir_all(p);
        }
    }
}

/// Re-reads a capture from its working folder (for "Show last capture" after the thumbnail closed).
pub fn load_current(id: u64) -> Option<Image> {
    let p = with(id, |c| {
        c.wait_ready();
        c.current()
    })?;
    capture::decode_png(&std::fs::read(p).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_fill_and_stay_legal() {
        let n = file_name("Shot {date} {size} a/b:c", 10, 20);
        assert!(n.starts_with("Shot 20"));
        assert!(n.contains("10x20"));
        assert!(!n.contains('/') && !n.contains(':'));
        assert!(!file_name("   ", 1, 1).is_empty());
    }

    #[test]
    fn edited_path_adds_suffix_and_avoids_collisions() {
        let dir = std::env::temp_dir().join(format!("screencut-edited-path-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let orig = dir.join("Shot.png");
        let p1 = edited_path(&orig, "png");
        assert_eq!(p1, dir.join("Shot (edited).png"));
        std::fs::write(&p1, b"x").unwrap();
        let p2 = edited_path(&orig, "png");
        assert_eq!(p2, dir.join("Shot (edited 2).png"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
