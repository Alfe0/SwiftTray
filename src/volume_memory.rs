//! Device-scoped, durable per-app volume settings. No worker/service is needed.
//! Only stable application identities (AUMID/executable) are persisted.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::{self, Write}, path::{Path, PathBuf}, time::{Duration, Instant}};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RememberedVolume {
    pub level: f32,
    pub muted: bool,
}

impl RememberedVolume {
    pub fn valid(self) -> Option<Self> {
        if self.level.is_finite() && (0.0..=1.0).contains(&self.level) {
            Some(self)
        } else { None }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct VolumeFile {
    version: u32,
    // Endpoint ID -> stable app ID -> gain/mute.
    devices: HashMap<String, HashMap<String, RememberedVolume>>,
}

pub struct VolumeMemory {
    data: VolumeFile,
    dirty: bool,
    last_change: Instant,
}

impl VolumeMemory {
    pub fn file() -> PathBuf {
        let root = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let folder = if crate::updates::is_experimental_build() { "SwiftTray-Lab" } else { "SwiftTray" };
        root.join(folder).join("volume-memory.json")
    }

    fn read(path: &Path) -> io::Result<VolumeFile> {
        let bytes = fs::read(path)?;
        serde_json::from_slice(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    pub fn load() -> Self {
        let path = Self::file();
        let data = Self::read(&path).or_else(|_| Self::read(&path.with_extension("json.bak")))
            .unwrap_or_default();
        Self { data, dirty: false, last_change: Instant::now() }
    }

    pub fn get(&self, device: &str, app: &str) -> Option<RememberedVolume> {
        if device.is_empty() || !is_stable_app(app) { return None; }
        self.data.devices.get(device)?.get(app).copied()?.valid()
    }

    pub fn remember(&mut self, device: &str, app: &str, value: RememberedVolume) {
        if device.is_empty() || !is_stable_app(app) { return; }
        let Some(value) = value.valid() else { return; };
        let entries = self.data.devices.entry(device.to_owned()).or_default();
        // Ignore trivial Core Audio rounding differences to avoid write churn.
        if entries.get(app).is_some_and(|old| old.muted == value.muted &&
            (old.level - value.level).abs() < 0.001) { return; }
        entries.insert(app.to_owned(), value);
        self.dirty = true;
        self.last_change = Instant::now();
    }

    pub fn save_if_due(&mut self) {
        if self.dirty && self.last_change.elapsed() >= Duration::from_millis(750) {
            let _ = self.flush(); // Keep memory dirty on I/O failure so we retry later.
        }
    }

    pub fn flush(&mut self) -> io::Result<()> {
        if !self.dirty { return Ok(()); }
        let path = Self::file();
        let parent = path.parent().expect("volume-memory parent");
        fs::create_dir_all(parent)?;
        self.data.version = 1;
        let bytes = serde_json::to_vec_pretty(&self.data).map_err(io::Error::other)?;
        let temporary = path.with_extension("json.tmp");
        let backup = path.with_extension("json.bak");
        {
            let mut file = fs::File::create(&temporary)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        // Preserve a known-good fallback. Do not clobber it with corrupt JSON.
        if Self::read(&path).is_ok() { fs::copy(&path, &backup)?; }
        // std::fs::rename cannot replace an existing file on Windows. Back up
        // first, then remove the old primary; the .bak survives an interrupted swap.
        if path.exists() { fs::remove_file(&path)?; }
        fs::rename(&temporary, &path)?;
        self.dirty = false;
        Ok(())
    }
}

fn is_stable_app(app: &str) -> bool {
    (app.starts_with("aumid:") && app.len() > 6) ||
    (app.starts_with("app:") && app.len() > 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_and_app_levels_are_independent() {
        let mut mem = VolumeMemory {data: VolumeFile::default(), dirty: false, last_change: Instant::now()};
        let app = "app:c:\\program files\\browser.exe";
        mem.remember("speakers", app, RememberedVolume { level: 0.3, muted: false });
        mem.remember("headphones", app, RememberedVolume { level: 0.8, muted: true });
        assert_eq!(mem.get("speakers", app).unwrap().level, 0.3);
        assert_eq!(mem.get("headphones", app).unwrap().level, 0.8);
        assert!(mem.get("headphones", app).unwrap().muted);
    }

    #[test]
    fn previously_unused_device_has_no_transferred_preference() {
        let mut mem = VolumeMemory {data: VolumeFile::default(), dirty: false, last_change: Instant::now()};
        let app = "app:c:\\games\\example.exe";
        mem.remember("headphones-a", app, RememberedVolume { level: 0.90, muted: false });
        // The Windows-supplied initial session level on headphones-b is not
        // known to this store. Never invent or copy a level from device a.
        assert!(mem.get("headphones-b", app).is_none());
        mem.remember("headphones-b", app, RememberedVolume { level: 0.10, muted: true });
        assert_eq!(mem.get("headphones-a", app).unwrap().level, 0.90);
        assert_eq!(mem.get("headphones-b", app).unwrap(), RememberedVolume { level: 0.10, muted: true });
    }

    #[test]
    fn unstable_and_invalid_values_are_never_persisted() {
        let mut mem = VolumeMemory {data: VolumeFile::default(), dirty: false, last_change: Instant::now()};
        mem.remember("dev", "pid:52", RememberedVolume { level: 0.4, muted: false });
        mem.remember("dev", "app:ok", RememberedVolume { level: f32::NAN, muted: false });
        assert!(mem.get("dev", "pid:52").is_none());
        assert!(mem.get("dev", "app:ok").is_none());
        assert!(!mem.dirty);
    }

    #[test]
    fn roundtrip_json_with_mute_and_volume_zero() {
        let mut mem = VolumeMemory {data: VolumeFile::default(), dirty: false, last_change: Instant::now()};
        mem.remember("usb", "aumid:test.app", RememberedVolume { level: 0.0, muted: true });
        let text = serde_json::to_string(&mem.data).unwrap();
        let restored: VolumeFile = serde_json::from_str(&text).unwrap();
        let remembered = restored.devices["usb"]["aumid:test.app"];
        assert_eq!(remembered.level, 0.0);
        assert!(remembered.muted);
    }
}
