//! Meetings: recorded on this computer, transcribed on this computer, and
//! thrown away after a few days unless starred.

mod record;

use crate::managers::transcription::{ChunkControl, TranscriptionManager};
use crate::managers::transcription_jobs::TranscriptionJobManager;
use crate::settings;
use anyhow::{anyhow, Result};
use hound::{WavReader, WavWriter};
use log::{info, warn};
use record::{wav_spec, Recorder, RATE};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum MeetingState {
    Recording,
    Transcribing,
    Done,
    Failed,
}

#[derive(Serialize, Deserialize, Clone, Debug, specta::Type)]
pub struct Line {
    /// Seconds from the start.
    pub at: u32,
    /// Said into the microphone, not heard from the call.
    pub you: bool,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, specta::Type)]
pub struct Meeting {
    pub id: String,
    pub title: String,
    /// Unix seconds.
    pub started: u32,
    pub seconds: u32,
    pub starred: bool,
    pub state: MeetingState,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub lines: Vec<Line>,
}

struct Running {
    id: String,
    started: std::time::Instant,
    recorder: Recorder,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
/// Held while a meeting's file is read and written again.
static FILES: Mutex<()> = Mutex::new(());

fn root(app: &AppHandle) -> Result<PathBuf> {
    Ok(crate::portable::app_data_dir(app)?.join("meetings"))
}

/// The folder of one meeting. An id is only digits, so it can't lead elsewhere.
fn folder(app: &AppHandle, id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(anyhow!("That is not a meeting"));
    }
    Ok(root(app)?.join(id))
}

fn read(folder: &Path) -> Result<Meeting> {
    Ok(serde_json::from_slice(&fs::read(
        folder.join("meeting.json"),
    )?)?)
}

fn write(folder: &Path, meeting: &Meeting) -> Result<()> {
    let draft = folder.join("meeting.json.new");
    fs::write(&draft, serde_json::to_vec(meeting)?)?;
    fs::rename(draft, folder.join("meeting.json"))?;
    Ok(())
}

fn change(app: &AppHandle, id: &str, edit: impl FnOnce(&mut Meeting)) -> Result<()> {
    let folder = folder(app, id)?;
    {
        let _files = FILES.lock().unwrap_or_else(PoisonError::into_inner);
        let mut meeting = read(&folder)?;
        edit(&mut meeting);
        write(&folder, &meeting)?;
    }
    changed(app);
    Ok(())
}

fn changed(app: &AppHandle) {
    let _ = app.emit("meetings-changed", ());
}

fn all(app: &AppHandle) -> Vec<Meeting> {
    let Ok(entries) = root(app).and_then(|r| Ok(fs::read_dir(r)?)) else {
        return Vec::new();
    };
    let mut meetings: Vec<Meeting> = entries
        .flatten()
        .filter_map(|e| read(&e.path()).ok())
        .collect();
    meetings.sort_by(|a, b| b.started.cmp(&a.started));
    meetings
}

fn now() -> u32 {
    chrono::Utc::now().timestamp().max(0) as u32
}

pub fn is_recording() -> bool {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

pub fn start(app: &AppHandle) -> Result<String> {
    let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    if running.is_some() {
        return Err(anyhow!("A meeting is already being recorded"));
    }
    let settings = settings::get_settings(app);
    let started = now();
    let id = started.to_string();
    let folder = folder(app, &id)?;
    fs::create_dir_all(&folder)?;
    let recorder = match Recorder::start(
        folder.clone(),
        settings.selected_microphone.clone(),
        !settings.meeting_microphone_only,
    ) {
        Ok(recorder) => recorder,
        Err(e) => {
            let _ = fs::remove_dir_all(&folder);
            return Err(e);
        }
    };
    let title = format!("Meeting {}", chrono::Local::now().format("%d %b, %H:%M"));
    write(
        &folder,
        &Meeting {
            id: id.clone(),
            title,
            started,
            seconds: 0,
            starred: false,
            state: MeetingState::Recording,
            summary: String::new(),
            lines: Vec::new(),
        },
    )?;
    *running = Some(Running {
        id: id.clone(),
        started: std::time::Instant::now(),
        recorder,
    });
    changed(app);
    Ok(id)
}

pub fn stop(app: &AppHandle) -> Result<()> {
    let Some(running) = RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    else {
        return Ok(());
    };
    let seconds = running.started.elapsed().as_secs() as u32;
    drop(running.recorder);
    change(app, &running.id, |m| {
        m.seconds = seconds;
        m.state = MeetingState::Transcribing;
    })?;
    queue(app, &running.id);
    Ok(())
}

fn queue(app: &AppHandle, id: &str) {
    app.state::<Arc<TranscriptionJobManager>>()
        .queue_meeting(id.to_string());
}

/// The id and length so far of the meeting being recorded.
fn recording() -> Option<(String, u32)> {
    RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|r| (r.id.clone(), r.started.elapsed().as_secs() as u32))
}

/// At start-up: picks up meetings that were cut short and clears old ones.
pub fn resume(app: &AppHandle) {
    for meeting in all(app) {
        match meeting.state {
            MeetingState::Recording => {
                let length = folder(app, &meeting.id)
                    .ok()
                    .and_then(|f| WavReader::open(f.join("you.wav")).ok())
                    .map_or(0, |r| r.duration() / RATE);
                let _ = change(app, &meeting.id, |m| {
                    m.seconds = length;
                    m.state = MeetingState::Transcribing;
                });
                queue(app, &meeting.id);
            }
            MeetingState::Transcribing => queue(app, &meeting.id),
            _ => {}
        }
    }
    // Cleared on time even when the Meetings page is never opened.
    let app = app.clone();
    std::thread::spawn(move || loop {
        clear_old(&app);
        std::thread::sleep(std::time::Duration::from_secs(3600));
    });
}

fn expired(meeting: &Meeting, keep_days: u32, now: u32) -> bool {
    keep_days > 0
        && !meeting.starred
        && matches!(meeting.state, MeetingState::Done | MeetingState::Failed)
        && now.saturating_sub(meeting.started) > keep_days.saturating_mul(86_400)
}

/// Sends meetings past their time to the Recycle Bin.
fn clear_old(app: &AppHandle) {
    let keep = settings::get_settings(app).meeting_keep_days;
    let now = now();
    for meeting in all(app).iter().filter(|m| expired(m, keep, now)) {
        if let Ok(folder) = folder(app, &meeting.id) {
            if let Err(e) = recycle(&folder) {
                warn!("Could not clear an old meeting: {e}");
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn recycle(path: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };
    // The list of paths ends with two zeros.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    // SAFETY: the structure and the path list outlive the call.
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code != 0 {
        return Err(anyhow!("Windows could not move it to the Recycle Bin"));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn recycle(path: &Path) -> Result<()> {
    Ok(fs::remove_dir_all(path)?)
}

/// Longest stretch of one speaker sent to the model at once.
const BLOCK: usize = 30 * RATE as usize;
/// Quieter than this is taken as nobody speaking.
const SILENCE: f32 = 0.0015;

/// Brings a quiet stretch up to a level the model hears well.
fn boost(samples: &mut [f32]) {
    let peak = samples.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
    if peak > 0.0 {
        let gain = (0.6 / peak).clamp(1.0, 40.0);
        samples.iter_mut().for_each(|s| *s *= gain);
    }
}

fn loudness(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

/// Where to end a block: the quietest moment of its last ten seconds.
fn cut(block: &[f32]) -> usize {
    let window = RATE as usize / 5;
    let from = block.len().saturating_sub(10 * RATE as usize);
    block[from..]
        .chunks_exact(window)
        .enumerate()
        .min_by(|a, b| loudness(a.1).total_cmp(&loudness(b.1)))
        .map_or(block.len(), |(i, _)| from + i * window + window / 2)
}

/// The words of one track, block by block. `None` if stopped.
fn transcribe_track(
    tm: &TranscriptionManager,
    control: &dyn ChunkControl,
    path: &Path,
    you: bool,
) -> Result<Option<Vec<Line>>> {
    let mut reader = WavReader::open(path)?;
    let mut samples = reader.samples::<i16>();
    let mut block: Vec<f32> = Vec::new();
    let mut done = 0usize;
    let mut lines = Vec::new();
    loop {
        while block.len() < BLOCK {
            let Some(sample) = samples.next() else { break };
            block.push(sample? as f32 / i16::MAX as f32);
        }
        if block.is_empty() {
            return Ok(Some(lines));
        }
        let end = if block.len() < BLOCK {
            block.len()
        } else {
            cut(&block)
        };
        let mut part: Vec<f32> = block.drain(..end).collect();
        // Silence would only invite the model to invent words.
        if part
            .chunks(RATE as usize / 2)
            .any(|w| loudness(w) > SILENCE)
        {
            boost(&mut part);
            let Some(heard) = tm.transcribe_in_chunks(part, control)? else {
                return Ok(None);
            };
            let text = heard.text.trim().to_string();
            if !text.is_empty() {
                lines.push(Line {
                    at: (done / RATE as usize) as u32,
                    you,
                    text,
                });
            }
        }
        done += end;
    }
}

/// Both tracks as one file, for playing back.
fn mix(folder: &Path) -> Result<()> {
    let mut you = WavReader::open(folder.join("you.wav"))?;
    let mut others = WavReader::open(folder.join("others.wav")).ok();
    let length = you
        .duration()
        .max(others.as_ref().map_or(0, |r| r.duration()));
    let mut you = you.samples::<i16>();
    let mut others = others.as_mut().map(|r| r.samples::<i16>());
    let mut out = WavWriter::create(folder.join("audio.wav"), wav_spec())?;
    for _ in 0..length {
        let a = you.next().transpose()?.unwrap_or(0);
        let b = match others.as_mut() {
            Some(samples) => samples.next().transpose()?.unwrap_or(0),
            None => 0,
        };
        out.write_sample(a.saturating_add(b))?;
    }
    out.finalize()?;
    Ok(())
}

/// Run by the transcription job thread.
pub fn transcribe(app: &AppHandle, id: &str, control: &dyn ChunkControl) {
    let result = (|| -> Result<Option<Vec<Line>>> {
        let folder = folder(app, id)?;
        let tm = Arc::clone(&app.state::<Arc<TranscriptionManager>>());
        let model = settings::get_settings(app).meeting_model;
        let own = !model.is_empty() && tm.get_current_model().as_deref() != Some(&model);
        if own {
            tm.load_model(&model)?;
        }
        let tracks = (|| {
            let mut lines = Vec::new();
            for (file, you) in [("you.wav", true), ("others.wav", false)] {
                let path = folder.join(file);
                if path.exists() {
                    match transcribe_track(&tm, control, &path, you)? {
                        Some(found) => lines.extend(found),
                        None => return Ok(None),
                    }
                }
            }
            lines.sort_by_key(|l| l.at);
            Ok::<_, anyhow::Error>(Some(lines))
        })();
        // The next dictation loads its own model again.
        if own {
            if let Err(e) = tm.unload_model() {
                warn!("Could not put the meeting model away: {e}");
            }
        }
        let tracks = tracks?;
        if tracks.is_some() {
            mix(&folder)?;
            let _ = fs::remove_file(folder.join("you.wav"));
            let _ = fs::remove_file(folder.join("others.wav"));
        }
        Ok(tracks)
    })();
    let outcome = match result {
        Ok(Some(lines)) => change(app, id, |m| {
            m.lines = lines;
            m.state = MeetingState::Done;
        }),
        Ok(None) => Ok(()),
        Err(e) => {
            warn!("Meeting {id} could not be transcribed: {e}");
            change(app, id, |m| m.state = MeetingState::Failed)
        }
    };
    if let Err(e) = outcome {
        info!("Meeting {id} is gone: {e}");
    }
}

#[derive(Serialize, specta::Type)]
pub struct MeetingList {
    /// Without their lines.
    pub meetings: Vec<Meeting>,
    pub recording: Option<String>,
    pub recorded_seconds: u32,
}

fn said(e: anyhow::Error) -> String {
    e.to_string()
}

/// Meetings whose title or words contain `query`, newest first.
#[tauri::command]
#[specta::specta]
pub async fn list_meetings(app: AppHandle, query: String) -> MeetingList {
    clear_old(&app);
    let wanted = query.trim().to_lowercase();
    let mut meetings = all(&app);
    meetings.retain(|m| {
        wanted.is_empty()
            || m.title.to_lowercase().contains(&wanted)
            || m.lines
                .iter()
                .any(|l| l.text.to_lowercase().contains(&wanted))
    });
    meetings.iter_mut().for_each(|m| m.lines.clear());
    let running = recording();
    MeetingList {
        meetings,
        recording: running.as_ref().map(|r| r.0.clone()),
        recorded_seconds: running.map_or(0, |r| r.1),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn get_meeting(app: AppHandle, id: String) -> Result<Meeting, String> {
    folder(&app, &id).and_then(|f| read(&f)).map_err(said)
}

/// Where the meeting's sound is, for the player.
#[tauri::command]
#[specta::specta]
pub async fn get_meeting_audio(app: AppHandle, id: String) -> Result<String, String> {
    let path = folder(&app, &id).map_err(said)?.join("audio.wav");
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
#[specta::specta]
pub async fn start_meeting(app: AppHandle) -> Result<String, String> {
    start(&app).map_err(said)
}

#[tauri::command]
#[specta::specta]
pub async fn stop_meeting(app: AppHandle) -> Result<(), String> {
    stop(&app).map_err(said)
}

#[tauri::command]
#[specta::specta]
pub async fn update_meeting(
    app: AppHandle,
    id: String,
    title: String,
    starred: bool,
) -> Result<(), String> {
    change(&app, &id, |m| {
        let title: String = title.trim().chars().take(120).collect();
        if !title.is_empty() {
            m.title = title;
        }
        m.starred = starred;
    })
    .map_err(said)
}

#[tauri::command]
#[specta::specta]
pub async fn retry_meeting(app: AppHandle, id: String) -> Result<(), String> {
    change(&app, &id, |m| m.state = MeetingState::Transcribing).map_err(said)?;
    queue(&app, &id);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_meeting(app: AppHandle, id: String) -> Result<(), String> {
    if recording().is_some_and(|r| r.0 == id) {
        return Err("Stop the recording first".into());
    }
    let folder = folder(&app, &id).map_err(said)?;
    recycle(&folder).map_err(said)?;
    changed(&app);
    Ok(())
}

/// Characters of transcript the model is given at once.
const PART: usize = 3000;

fn parts(lines: &[Line]) -> Vec<String> {
    let mut parts = vec![String::new()];
    for line in lines {
        let who = if line.you { "Me" } else { "Them" };
        let text = format!("{who}: {}\n", line.text);
        let last = parts.last_mut().unwrap();
        if !last.is_empty() && last.len() + text.len() > PART {
            parts.push(text);
        } else {
            last.push_str(&text);
        }
    }
    parts.retain(|p| !p.is_empty());
    parts
}

const SUMMARISE: &str = "Summarise this part of a meeting in a few short points. \
    Then, under the line 'To do:', list only the tasks someone agreed to. \
    Keep every number and name. Answer in the language of the meeting.";

/// Writes the main points and tasks with the writing model, part by part.
#[tauri::command]
#[specta::specta]
pub async fn summarise_meeting(app: AppHandle, id: String) -> Result<(), String> {
    let meeting = folder(&app, &id).and_then(|f| read(&f)).map_err(said)?;
    let mut points = Vec::new();
    for part in parts(&meeting.lines) {
        points.push(crate::rewrite::ask(&app, SUMMARISE, &part).await?);
    }
    if points.is_empty() {
        return Err("There is nothing to summarise".into());
    }
    change(&app, &id, |m| m.summary = points.join("\n\n")).map_err(said)
}

#[cfg(test)]
mod tests {
    use super::{cut, expired, parts, Line, Meeting, MeetingState, RATE};

    fn meeting(started: u32, starred: bool) -> Meeting {
        Meeting {
            id: started.to_string(),
            title: "t".into(),
            started,
            seconds: 1,
            starred,
            state: MeetingState::Done,
            summary: String::new(),
            lines: Vec::new(),
        }
    }

    #[test]
    fn only_old_unstarred_meetings_go() {
        let now = 30 * 86_400;
        assert!(expired(&meeting(0, false), 7, now));
        assert!(!expired(&meeting(0, true), 7, now));
        assert!(!expired(&meeting(0, false), 0, now));
        let mut failed = meeting(0, false);
        failed.state = MeetingState::Failed;
        assert!(expired(&failed, 7, now));
        failed.state = MeetingState::Transcribing;
        assert!(!expired(&failed, 7, now));
        assert!(!expired(&meeting(now - 86_400, false), 7, now));
    }

    #[test]
    fn a_block_ends_in_the_pause() {
        let mut block = vec![0.5; 30 * RATE as usize];
        let pause = 25 * RATE as usize;
        block[pause..pause + RATE as usize / 5].fill(0.0);
        assert!(cut(&block).abs_diff(pause + RATE as usize / 10) < RATE as usize / 5);
    }

    #[test]
    fn long_meetings_are_cut_into_parts() {
        let line = Line {
            at: 0,
            you: true,
            text: "a".repeat(1400),
        };
        assert_eq!(parts(&[line.clone(), line.clone(), line]).len(), 2);
        assert!(parts(&[]).is_empty());
    }
}
