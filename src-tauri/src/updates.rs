//! New versions come from the GitHub releases page. Each one is signed, and
//! only a matching signature is installed.

use crate::managers::audio::AudioRecordingManager;
use crate::{portable, settings};
use serde::Serialize;
use specta::Type;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

const HOW_OFTEN: Duration = Duration::from_secs(6 * 3600);

/// A newer version that can be installed.
#[derive(Serialize, Clone, Type)]
pub struct Update {
    pub version: String,
    pub notes: String,
}

static FOUND: Mutex<Option<Update>> = Mutex::new(None);

fn keep(update: Option<Update>) {
    *FOUND.lock().unwrap_or_else(PoisonError::into_inner) = update;
}

/// A portable copy is a folder the user replaces; the installer would not.
fn can_update() -> bool {
    !portable::is_portable() && !settings::update_checks_forced_disabled()
}

async fn look(app: &AppHandle) -> Result<Option<Update>, String> {
    if !can_update() {
        return Ok(None);
    }
    let found = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .map(|u| Update {
            version: u.version.clone(),
            notes: u.body.clone().unwrap_or_default(),
        });
    keep(found.clone());
    let _ = app.emit("update-found", found.clone());
    Ok(found)
}

/// Restarting would cut off whatever is being recorded.
fn busy(app: &AppHandle) -> bool {
    app.state::<Arc<AudioRecordingManager>>().is_recording() || crate::meetings::is_recording()
}

async fn install(app: &AppHandle) -> Result<(), String> {
    if busy(app) {
        return Err("Finish the recording first, then install.".into());
    }
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("You already have the newest version.")?;
    let (mut done, mut shown) = (0u64, 0u64);
    let progress = app.clone();
    let bytes = update
        .download(
            move |chunk, total| {
                done += chunk as u64;
                let percent = total.map_or(0, |t| done * 100 / t.max(1));
                if percent != shown {
                    shown = percent;
                    let _ = progress.emit("update-progress", percent as u32);
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    // Something may have started while it downloaded.
    if busy(app) {
        return Err("Finish the recording first, then install.".into());
    }
    update.install(bytes).map_err(|e| e.to_string())?;
    app.restart()
}

/// Looks at startup and every few hours, unless checking is off. With
/// automatic installing on, only the startup look installs, so the app never
/// restarts in the middle of the day.
pub fn watch(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut starting = true;
        loop {
            let settings = settings::get_settings(&app);
            if settings::update_checks_effectively_enabled(&settings) {
                match look(&app).await {
                    Ok(Some(_)) if starting && settings.auto_install_updates => {
                        if let Err(e) = install(&app).await {
                            log::warn!("Automatic update failed: {e}");
                        }
                    }
                    Ok(_) => {}
                    Err(e) => log::info!("Update check failed: {e}"),
                }
            }
            starting = false;
            let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(HOW_OFTEN)).await;
        }
    });
}

#[tauri::command]
#[specta::specta]
pub async fn check_for_update(app: AppHandle) -> Result<Option<Update>, String> {
    look(&app).await
}

/// What the last look found.
#[tauri::command]
#[specta::specta]
pub fn found_update() -> Option<Update> {
    FOUND.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[tauri::command]
#[specta::specta]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    install(&app).await
}

/// Whether this copy came from the Microsoft Store, which updates it.
#[tauri::command]
#[specta::specta]
pub fn is_store_build() -> bool {
    cfg!(feature = "store")
}
