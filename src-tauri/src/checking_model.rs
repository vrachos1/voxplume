//! The optional smart-suggestions pack: a small text model run by llama.cpp.
//! It is started for one check and stopped right after, so its memory is free.
//! Its changes are only ever offered; the user accepts each one.

use crate::checking::Issue;
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// Longer texts would not fit the model's window.
const MAX_CHARS: usize = 2_000;

pub(crate) struct Download {
    pub(crate) url: &'static str,
    pub(crate) name: &'static str,
    pub(crate) size: u64,
    pub(crate) sha256: &'static str,
}

const RUNNER: Download = Download {
    url: "https://github.com/ggml-org/llama.cpp/releases/download/b13725/llama-b13725-bin-win-vulkan-x64.zip",
    name: "runner.zip",
    size: RUNNER_SIZE,
    sha256: "93cf3156dadbaaed7759e25ef47632929f73ae99acf8f5161c4c88f4c5c1c531",
};
/// A writing model the user can choose.
struct Variant {
    id: &'static str,
    file: Download,
}

/// Smallest first. "balanced" keeps the file name of earlier installs.
const VARIANTS: [Variant; 9] = [
    Variant {
        id: "light",
        file: Download {
            url: "https://huggingface.co/unsloth/Qwen3.5-0.8B-GGUF/resolve/main/Qwen3.5-0.8B-Q4_K_M.gguf",
            name: "light.gguf",
            size: 532_517_120,
            sha256: "bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517",
        },
    },
    Variant {
        id: "balanced",
        file: Download {
            url: "https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf",
            name: "model.gguf",
            size: 1_280_835_840,
            sha256: "aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223",
        },
    },
    Variant {
        id: "granite",
        file: Download {
            url: "https://huggingface.co/unsloth/granite-4.1-3b-GGUF/resolve/main/granite-4.1-3b-Q4_K_M.gguf",
            name: "granite.gguf",
            size: 2_099_502_400,
            sha256: "ac08a622126e1feec0e3ae6b08505c8ecdd90d9d4002f07ac8820fd6169eb979",
        },
    },
    Variant {
        id: "ministral",
        file: Download {
            url: "https://huggingface.co/unsloth/Ministral-3-3B-Instruct-2512-GGUF/resolve/main/Ministral-3-3B-Instruct-2512-Q4_K_M.gguf",
            name: "ministral.gguf",
            size: 2_146_497_824,
            sha256: "fd46fc371ff0509bfa8657ac956b7de8534d7d9baaa4947975c0648c3aa397f4",
        },
    },
    Variant {
        id: "phi",
        file: Download {
            url: "https://huggingface.co/unsloth/Phi-4-mini-instruct-GGUF/resolve/main/Phi-4-mini-instruct-Q4_K_M.gguf",
            name: "phi.gguf",
            size: 2_491_874_272,
            sha256: "88c00229914083cd112853aab84ed51b87bdf6b9ce42f532d8c85c7c63b1730a",
        },
    },
    Variant {
        id: "strong",
        file: Download {
            url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf",
            name: "strong.gguf",
            size: 2_740_937_888,
            sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
        },
    },
    Variant {
        id: "gemma",
        file: Download {
            url: "https://huggingface.co/unsloth/gemma-4-E2B-it-GGUF/resolve/main/gemma-4-E2B-it-Q4_K_M.gguf",
            name: "gemma.gguf",
            size: 3_106_738_272,
            sha256: "740185b21d22ceb83a11c3aa62ad5842ef32c70f6096d756bbee85a1e4ec34b8",
        },
    },
    Variant {
        id: "gemma-large",
        file: Download {
            url: "https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF/resolve/main/gemma-4-E4B-it-Q4_K_M.gguf",
            name: "gemma-large.gguf",
            size: 4_977_171_584,
            sha256: "85a896a047553e842f25297ee5b031d64ff30147d9c4af17b1e4b394cd1fab87",
        },
    },
    Variant {
        id: "largest",
        file: Download {
            url: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/main/Qwen3.5-9B-Q4_K_M.gguf",
            name: "largest.gguf",
            size: 5_680_522_464,
            sha256: "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8",
        },
    },
];
const DEFAULT: usize = 1;
/// Holds the id of the writing model in use.
const CHOICE: &str = "choice.txt";
const RUNNER_SIZE: u64 = 31192002;

pub const SIZE_KB: u32 = ((RUNNER_SIZE + VARIANTS[DEFAULT].file.size) / 1000) as u32;

#[derive(serde::Serialize, specta::Type)]
pub struct WritingModel {
    pub id: String,
    pub size_kb: u32,
    pub installed: bool,
    /// The one rewriting uses.
    pub chosen: bool,
}

fn has(folder: &Path, variant: &Variant) -> bool {
    std::fs::metadata(folder.join(variant.file.name))
        .is_ok_and(|file| file.len() == variant.file.size)
}

/// The chosen model if it is here, else the default, else any that is.
fn active(folder: &Path) -> Option<&'static Variant> {
    let chosen = std::fs::read_to_string(folder.join(CHOICE)).unwrap_or_default();
    VARIANTS
        .iter()
        .find(|v| v.id == chosen.trim() && has(folder, v))
        .or_else(|| Some(&VARIANTS[DEFAULT]).filter(|v| has(folder, v)))
        .or_else(|| VARIANTS.iter().find(|v| has(folder, v)))
}

pub fn list(folder: &Path) -> Vec<WritingModel> {
    let chosen = active(folder).map(|v| v.id);
    VARIANTS
        .iter()
        .map(|v| WritingModel {
            id: v.id.into(),
            size_kb: (v.file.size / 1000) as u32,
            installed: has(folder, v),
            chosen: chosen == Some(v.id),
        })
        .collect()
}

fn variant(id: &str) -> Result<&'static Variant, String> {
    VARIANTS
        .iter()
        .find(|v| v.id == id)
        .ok_or_else(|| "Unknown writing model".to_string())
}

/// Rewriting uses this model from now on.
pub fn choose(folder: &Path, id: &str) -> Result<(), String> {
    let v = variant(id)?;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    std::fs::write(folder.join(CHOICE), v.id).map_err(|e| e.to_string())
}

/// Deletes one model; the runner and the others stay.
pub fn remove(folder: &Path, id: &str) -> Result<(), String> {
    let file = folder.join(variant(id)?.file.name);
    // A loaded model cannot be deleted.
    WARM.try_lock()
        .map_err(|_| "Wait for the current check to finish")?
        .take();
    std::fs::remove_file(file).map_err(|e| e.to_string())
}

/// Percent of the pack fetched so far.
static PROGRESS: AtomicU32 = AtomicU32::new(0);
/// One model at a time: two would not fit in memory.
static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn progress() -> u32 {
    PROGRESS.load(Ordering::Relaxed)
}

fn server(folder: &Path) -> PathBuf {
    folder.join("runner").join("llama-server.exe")
}

pub fn installed(folder: &Path) -> bool {
    server(folder).is_file() && active(folder).is_some()
}

/// Set by Cancel; cleared when a download starts.
static CANCELLED: AtomicBool = AtomicBool::new(false);

pub fn cancel() {
    CANCELLED.store(true, Ordering::Relaxed);
}

/// Every large download starts here, so an earlier Cancel does not stop it.
pub(crate) fn begin() {
    CANCELLED.store(false, Ordering::Relaxed);
    PROGRESS.store(0, Ordering::Relaxed);
}

/// Streams one file to disk and keeps it only if it is exactly the expected one.
pub(crate) async fn fetch(
    folder: &Path,
    file: &Download,
    before: u64,
    total: u64,
) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("Download failed: {e}");
    let part = folder.join(format!("{}.part", file.name));
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| failed(&e))?;
    let mut stream = client
        .get(file.url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|e| failed(&e))?
        .bytes_stream();
    let mut out = std::fs::File::create(&part).map_err(|e| failed(&e))?;
    let mut hasher = Sha256::new();
    let mut fetched = 0;
    while let Some(chunk) = tokio::time::timeout(Duration::from_secs(60), stream.next())
        .await
        .map_err(|_| "Download stopped answering".to_string())?
    {
        let chunk = chunk.map_err(|e| failed(&e))?;
        if CANCELLED.load(Ordering::Relaxed) {
            drop(out);
            let _ = std::fs::remove_file(&part);
            return Err("Download cancelled".into());
        }
        fetched += chunk.len() as u64;
        if fetched > file.size {
            break;
        }
        hasher.update(&chunk);
        out.write_all(&chunk).map_err(|e| failed(&e))?;
        PROGRESS.store(((before + fetched) * 100 / total) as u32, Ordering::Relaxed);
    }
    drop(out);
    if fetched != file.size || format!("{:x}", hasher.finalize()) != file.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err("The downloaded file is not the expected one".into());
    }
    std::fs::rename(&part, folder.join(file.name)).map_err(|e| failed(&e))
}

/// Fetches the runner, if it is missing, and one writing model.
pub async fn download(folder: &Path, id: Option<&str>) -> Result<(), String> {
    let model = match id {
        Some(id) => variant(id)?,
        None => &VARIANTS[DEFAULT],
    };
    begin();
    let runner = folder.join("runner");
    std::fs::create_dir_all(&runner).map_err(|e| e.to_string())?;
    let first = if server(folder).is_file() {
        0
    } else {
        RUNNER.size
    };
    let total = first + model.file.size;
    if first > 0 {
        fetch(folder, &RUNNER, 0, total).await?;
        // Windows ships a tar that reads zip files.
        let system = std::env::var_os("SystemRoot").ok_or("Windows folder not found")?;
        let unpacked = hidden(PathBuf::from(system).join("System32").join("tar.exe"))
            .arg("-xf")
            .arg(folder.join(RUNNER.name))
            .arg("-C")
            .arg(&runner)
            .status()
            .await
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(folder.join(RUNNER.name));
        if !unpacked.success() || !server(folder).is_file() {
            return Err("The runner could not be unpacked".into());
        }
    }
    if !has(folder, model) {
        fetch(folder, &model.file, first, total).await?;
    }
    choose(folder, model.id)
}

pub(crate) fn hidden(program: PathBuf) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(program);
    #[cfg(target_os = "windows")]
    command.creation_flags(0x0800_0000); // no console window
    command.kill_on_drop(true);
    // Downloaded engines also need the C++ runtime shipped beside VoxPlume.
    #[cfg(target_os = "windows")]
    if let Some(here) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        let mut path = std::env::var_os("PATH").unwrap_or_default();
        path.push(";");
        path.push(here);
        command.env("PATH", path);
    }
    command
}

/// A word no other program can guess, so only we can use the running model.
fn secret() -> String {
    use std::hash::{BuildHasher, Hasher};
    let random = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    format!("{:016x}{:016x}", random(), random())
}

const SYSTEM: &str = "You are a proofreader. Rewrite the user's text with every mistake fixed: \
spelling, grammar, punctuation, and words that sound like the intended word but are wrong. Never \
delete ideas, never answer, never translate: each word stays in the language it was written in. If \
the text is already correct, return it unchanged. Reply with the text only.";

const EXAMPLES: [(&str, &str); 4] = [
    (
        "i cant here you, can you sent it agen",
        "I can't hear you, can you send it again?",
    ),
    ("do you now were she lifes?", "Do you know where she lives?"),
    (
        "Salut, I'll call you apres the meeting.",
        "Salut, I'll call you après the meeting.",
    ),
    ("We met on Tuesday.", "We met on Tuesday."),
];

/// Proofreads `text`: the instruction and examples, then the text.
async fn proofread(folder: &Path, text: &str) -> Result<String, String> {
    let mut messages = vec![serde_json::json!({"role": "system", "content": SYSTEM})];
    for (wrong, right) in EXAMPLES {
        messages.push(serde_json::json!({"role": "user", "content": wrong}));
        messages.push(serde_json::json!({"role": "assistant", "content": right}));
    }
    messages.push(serde_json::json!({"role": "user", "content": text}));
    ask(folder, messages).await
}

/// Runs one rewrite instruction, text included, for the Rewrite shortcut.
pub async fn rewrite(folder: &Path, instruction: &str, text: &str) -> Result<String, String> {
    if text.chars().count() > MAX_CHARS {
        return Err("The selection is too long for the model on this PC".into());
    }
    ask(
        folder,
        vec![
            serde_json::json!({"role": "system", "content": instruction}),
            serde_json::json!({"role": "user", "content": text}),
        ],
    )
    .await
}

/// A running model, kept so the next request does not wait for it to load.
struct Warm {
    // Ends the program when this is dropped.
    child: tokio::process::Child,
    port: u16,
    model: PathBuf,
    base: String,
    key: String,
    used: Instant,
}

static WARM: tokio::sync::Mutex<Option<Warm>> = tokio::sync::Mutex::const_new(None);
/// How long an unused model stays in memory.
const IDLE: Duration = Duration::from_secs(300);

/// Lets go of the model once nothing has asked for it for a while.
fn unload_when_idle() {
    tauri::async_runtime::spawn(async {
        loop {
            let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(IDLE / 5)).await;
            let mut warm = WARM.lock().await;
            match warm.as_ref() {
                Some(model) if model.used.elapsed() < IDLE => {}
                _ => {
                    *warm = None;
                    return;
                }
            }
        }
    });
}

async fn start(folder: &Path, model: &Path) -> Result<Warm, String> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|socket| socket.local_addr())
        .map_err(|e| e.to_string())?
        .port();
    let key = secret();
    let mut child = hidden(server(folder))
        .arg("-m")
        .arg(model)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .args([
            "--api-key",
            &key,
            "-ngl",
            "99",
            "-c",
            "4096",
            "--jinja",
            "--no-warmup",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("The text model did not start: {e}"))?;
    crate::languagetool::end_with_us(&child)?;
    let base = format!("http://127.0.0.1:{port}");
    let client = crate::local_port::client(90)?;
    let started = Instant::now();
    loop {
        let ready = client.get(format!("{base}/health")).send().await;
        if ready.is_ok_and(|reply| reply.status().is_success()) {
            break;
        }
        if child.try_wait().ok().flatten().is_some() || started.elapsed().as_secs() > 90 {
            return Err("The text model did not start".into());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    if !child
        .id()
        .is_some_and(|pid| crate::local_port::owned_by(port, pid))
    {
        return Err("Another program answered in place of the text model".into());
    }
    Ok(Warm {
        child,
        port,
        model: model.to_path_buf(),
        base,
        key,
        used: Instant::now(),
    })
}

impl Warm {
    /// Still our own program on that port: another may take a port that was
    /// left, and would then be sent the text.
    fn still_ours(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
            && self
                .child
                .id()
                .is_some_and(|pid| crate::local_port::owned_by(self.port, pid))
    }
}

/// Gets one answer, starting the model if it is not already loaded.
async fn ask(folder: &Path, messages: Vec<serde_json::Value>) -> Result<String, String> {
    let _one = BUSY.try_lock().map_err(|_| "A check is already running")?;
    let model = folder.join(active(folder).ok_or("Download this pack first")?.file.name);
    let mut warm = WARM.lock().await;
    let usable = warm
        .as_mut()
        .is_some_and(|running| running.model == model && running.still_ours());
    if !usable {
        *warm = None;
        *warm = Some(start(folder, &model).await?);
        unload_when_idle();
    }
    let running = warm.as_mut().ok_or("The text model did not start")?;
    running.used = Instant::now();
    let client = crate::local_port::client(90)?;
    let (base, key) = (running.base.clone(), running.key.clone());
    let body = serde_json::json!({
        "messages": messages,
        "temperature": 0,
        "max_tokens": 1500,
        "chat_template_kwargs": {"enable_thinking": false},
    });
    let reply: serde_json::Value = client
        .post(format!("{base}/v1/chat/completions"))
        .bearer_auth(&key)
        .json(&body)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|e| {
            *warm = None;
            format!("The text model did not answer: {e}")
        })?
        .json()
        .await
        .map_err(|e| format!("The text model did not answer: {e}"))?;
    let choice = &reply["choices"][0];
    if choice["finish_reason"] == "length" {
        return Err("The text is too long for the model".into());
    }
    let answer = choice["message"]["content"].as_str().unwrap_or("");
    let answer = answer.rsplit("</think>").next().unwrap_or("").trim();
    if answer.is_empty() {
        return Err("The text model returned nothing".into());
    }
    Ok(answer.to_string())
}

pub async fn suggest(folder: &Path, text: &str) -> Result<Vec<Issue>, String> {
    if !installed(folder) {
        return Err("Download this pack first".into());
    }
    if text.chars().count() > MAX_CHARS {
        return Err("The text is too long for smart suggestions".into());
    }
    let answer = proofread(folder, text).await?;
    changes(text, &answer)
}

/// Each word with where it starts and ends, in bytes.
fn tokens(text: &str) -> Vec<(usize, usize)> {
    text.split_whitespace()
        .map(|word| {
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            (start, start + word.len())
        })
        .collect()
}

/// The differences between the text and the model's answer, one per changed
/// stretch. Refuses an answer that rewrote most of the text.
fn changes(text: &str, answer: &str) -> Result<Vec<Issue>, String> {
    if !crate::rewrite::numbers_survive(text, answer) {
        return Err("The model changed a number, so nothing is suggested".into());
    }
    let (old, new) = (tokens(text), tokens(answer));
    let old_word = |i: usize| &text[old[i].0..old[i].1];
    let new_word = |j: usize| &answer[new[j].0..new[j].1];
    // Longest common subsequence, from the end.
    let mut same = vec![vec![0u32; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            same[i][j] = if old_word(i) == new_word(j) {
                same[i + 1][j + 1] + 1
            } else {
                same[i + 1][j].max(same[i][j + 1])
            };
        }
    }
    let mut hunks: Vec<(usize, usize, usize, usize)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old_word(i) == new_word(j) {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let (from_i, from_j) = (i, j);
        while (i < old.len() || j < new.len())
            && !(i < old.len() && j < new.len() && old_word(i) == new_word(j))
        {
            if j >= new.len() || (i < old.len() && same[i + 1][j] >= same[i][j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        hunks.push((from_i, i, from_j, j));
    }
    let changed: usize = hunks.iter().map(|hunk| hunk.1 - hunk.0).sum();
    if old.len() >= 4 && changed * 10 > old.len() * 6 {
        return Err("The model rewrote most of the text, so nothing is suggested".into());
    }
    let utf16 = |part: &str| part.encode_utf16().count() as u32;
    Ok(hunks
        .into_iter()
        .filter_map(|(mut a, mut b, mut c, mut d)| {
            // Words only added: take a neighbour along to have something to mark.
            if a == b {
                if a > 0 {
                    (a, c) = (a - 1, c - 1);
                } else if b < old.len() {
                    (b, d) = (b + 1, d + 1);
                } else {
                    return None;
                }
            }
            let (start, end) = (old[a].0, old[b - 1].1);
            let replacement = if c == d {
                String::new()
            } else {
                answer[new[c].0..new[d - 1].1].to_string()
            };
            Some(Issue {
                kind: crate::checking::Kind::Other,
                rule: String::new(),
                start: utf16(&text[..start]),
                length: utf16(&text[start..end]),
                found: text[start..end].to_string(),
                message: "Suggested change".into(),
                suggestions: vec![replacement],
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(text: &str, answer: &str) -> Vec<(String, String)> {
        changes(text, answer)
            .unwrap()
            .into_iter()
            .map(|issue| (issue.found, issue.suggestions[0].clone()))
            .collect()
    }

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn each_changed_stretch_is_one_suggestion() {
        assert_eq!(
            pairs("I now what you meen.", "I know what you mean."),
            [pair("now", "know"), pair("meen.", "mean.")]
        );
        assert_eq!(pairs("All good.", "All good."), []);
    }

    #[test]
    fn added_and_removed_words_can_be_applied() {
        assert_eq!(
            pairs("you know me?", "do you know me?"),
            [pair("you", "do you")]
        );
        assert_eq!(pairs("We met.", "We first met."), [pair("We", "We first")]);
        assert_eq!(
            pairs("it is very very big", "it is very big"),
            [pair("very", "")]
        );
    }

    #[test]
    fn a_translation_is_refused() {
        assert!(changes(
            "Bonjour, I'll send you the devis tomorrow.",
            "Bonjour, je vous enverrai le devis demain."
        )
        .is_err());
    }

    #[test]
    fn a_changed_number_is_refused() {
        assert!(changes("Pay 40 euros now please.", "Pay 50 euros now please.").is_err());
    }

    #[test]
    fn positions_count_as_the_page_counts_them() {
        let issue = &changes("😀 été is nise today", "😀 été is nice today").unwrap()[0];
        assert_eq!((issue.start, issue.length), (10, 4));
    }

    /// Run by hand with VOXPLUME_PACK set to an installed pack folder.
    /// Run by hand with VOXPLUME_PACK set: every built-in tone on one note.
    #[tokio::test]
    #[ignore]
    async fn the_real_model_follows_each_tone() {
        let folder = std::path::PathBuf::from(std::env::var("VOXPLUME_PACK").unwrap());
        let note = "hey so i cant make it friday, the report isnt done and i need 2 more \
                    days. can we move the call to monday at 10? sorry for the short notice";
        for skill in crate::settings::get_default_settings().post_process_prompts {
            if !skill.id.starts_with("voxplume_") {
                continue;
            }
            let started = std::time::Instant::now();
            let instruction = crate::rewrite::instruction(&skill.prompt);
            let answer = rewrite(&folder, &instruction, note)
                .await
                .map(|new| crate::rewrite::keep_digits(note, new));
            let kept = answer
                .as_ref()
                .is_ok_and(|new| crate::rewrite::numbers_survive(note, new));
            println!(
                "== {} ({:?}) numbers kept {kept}: {answer:?}",
                skill.name,
                started.elapsed()
            );
        }
    }

    #[tokio::test]
    #[ignore]
    async fn the_real_model_suggests_changes() {
        let folder = PathBuf::from(std::env::var("VOXPLUME_PACK").unwrap());
        for text in [
            "tel me you now me well?",
            "He go to the market yesterday and buyed two apple.",
            "Bonjour, I'll send you the devis tomorrow.",
            "Neither of the answers is correct.",
        ] {
            let started = Instant::now();
            let result = suggest(&folder, text).await.map(|issues| {
                issues
                    .into_iter()
                    .map(|i| format!("{} > {}", i.found, i.suggestions[0]))
                    .collect::<Vec<_>>()
            });
            println!("{:?} {text:?}: {result:?}", started.elapsed());
        }
        let prompt =
            "<text>\nhey can u send me the file, i need it today\n</text>\n\nRewrite in a \
                      clear, polite, professional tone. Keep the language of the text. Return only \
                      the new text.";
        let started = Instant::now();
        let result = rewrite(
            &folder,
            "Rewrite the message politely. Reply with it only.",
            prompt,
        )
        .await;
        println!("{:?} rewrite: {result:?}", started.elapsed());
    }
}

#[cfg(test)]
mod writing_models {
    use super::*;

    #[test]
    fn nothing_is_chosen_until_a_model_is_on_disk() {
        let folder = std::env::temp_dir().join("voxplume-writing-models-test");
        let _ = std::fs::remove_dir_all(&folder);
        choose(&folder, "strong").unwrap();
        assert!(list(&folder).iter().all(|m| !m.installed && !m.chosen));
        assert!(choose(&folder, "../elsewhere").is_err());
        assert_eq!(list(&folder).len(), 9);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
