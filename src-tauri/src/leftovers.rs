//! Files nobody needs any more go to the Recycle Bin: installers that updates
//! downloaded, and downloads that were given up on. Models, recordings and
//! settings are never touched.

use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// A download stopped this long ago is not going to be resumed.
const ABANDONED: Duration = Duration::from_secs(7 * 24 * 3600);

/// The updater names what it downloads `<app>-<version>-updater-…` or
/// `<app>-<version>-installer…`.
fn is_old_installer(name: &str, app: &str) -> bool {
    name.strip_prefix(app)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|rest| {
            rest.starts_with(|c: char| c.is_ascii_digit())
                && (rest.contains("-updater-") || rest.contains("-installer"))
        })
}

fn old_installers(temp: &Path, app: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(temp) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| is_old_installer(&e.file_name().to_string_lossy(), app))
        .map(|e| e.path())
        .collect()
}

fn abandoned_downloads(folder: &Path, depth: u8, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(data) = entry.metadata() else { continue };
        if data.is_dir() {
            if depth > 0 {
                abandoned_downloads(&path, depth - 1, found);
            }
        } else if path
            .extension()
            .is_some_and(|x| x == "part" || x == "partial")
            && data
                .modified()
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_some_and(|age| age > ABANDONED)
        {
            found.push(path);
        }
    }
}

/// Runs a while after startup, once an update's installer has closed.
pub fn tidy(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(120));
        let mut found = old_installers(&std::env::temp_dir(), &app.package_info().name);
        if let Ok(data) = app.path().app_data_dir() {
            abandoned_downloads(&data, 3, &mut found);
        }
        for path in found {
            match crate::meetings::recycle(&path) {
                Ok(()) => log::info!("Moved a leftover to the Recycle Bin: {path:?}"),
                Err(e) => log::warn!("Could not move {path:?}: {e}"),
            }
        }
    });
}

#[tauri::command]
#[specta::specta]
pub fn open_recycle_bin() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer")
        .arg("shell:RecycleBinFolder")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_old_installer;

    #[test]
    fn only_our_own_installers_are_leftovers() {
        assert!(is_old_installer("VoxPlume-1.2.0-updater-a1b2", "VoxPlume"));
        assert!(is_old_installer("VoxPlume-1.2.0-installer.exe", "VoxPlume"));
        assert!(!is_old_installer("VoxPlume-setup.exe", "VoxPlume"));
        assert!(!is_old_installer("VoxPlume-notes-installer", "VoxPlume"));
        assert!(!is_old_installer("Other-1.0.0-installer.exe", "VoxPlume"));
    }
}
