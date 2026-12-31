//! The optional LanguageTool pack: an open-source checker (LGPL) run as its own
//! program with its own Java, listening on this PC only. It is kept running for
//! a few minutes after a check, so the next one is instant.

use crate::checking::{Issue, Kind};
use crate::checking_model::{fetch, hidden, Download};
use crate::local_port::client;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const JAVA: Download = Download {
    url: "https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.21.1%2B2/OpenJDK17U-jre_x64_windows_hotspot_17.0.21.1_2.zip",
    name: "java.zip",
    size: 43_874_958,
    sha256: "739d8f2fd286dc2736d55cc8c9260980baefd275ad48cda242335bb0f08e0795",
};
const APP: Download = Download {
    url: "https://languagetool.org/download/LanguageTool-6.6.zip",
    name: "languagetool.zip",
    size: 251_998_221,
    sha256: "53600506b399bb5ffe1e4c8dec794fd378212f14aaf38ccef9b6f89314d11631",
};
pub const SIZE_KB: u32 = ((JAVA.size + APP.size) / 1000) as u32;

/// How long an unused checker stays in memory.
const IDLE: Duration = Duration::from_secs(5 * 60);

struct Server {
    child: tokio::process::Child,
    port: u16,
    base: String,
    used: Instant,
}

static SERVER: tokio::sync::Mutex<Option<Server>> = tokio::sync::Mutex::const_new(None);

fn java(folder: &Path) -> PathBuf {
    folder
        .join("java")
        .join("jdk-17.0.21.1+2-jre")
        .join("bin")
        .join("java.exe")
}

fn home(folder: &Path) -> PathBuf {
    folder.join("app").join("LanguageTool-6.6")
}

/// Written last, so a half-unpacked pack never counts.
const READY: &str = "ready";

pub fn installed(folder: &Path) -> bool {
    folder.join(READY).is_file()
        && java(folder).is_file()
        && home(folder).join("languagetool-server.jar").is_file()
}

pub async fn download(folder: &Path) -> Result<(), String> {
    crate::checking_model::begin();
    let total = JAVA.size + APP.size;
    let mut before = 0;
    for (file, into) in [(&JAVA, "java"), (&APP, "app")] {
        let target = folder.join(into);
        std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        fetch(folder, file, before, total).await?;
        before += file.size;
        // Windows ships a tar that reads zip files.
        let system = std::env::var_os("SystemRoot").ok_or("Windows folder not found")?;
        let unpacked = hidden(PathBuf::from(system).join("System32").join("tar.exe"))
            .arg("-xf")
            .arg(folder.join(file.name))
            .arg("-C")
            .arg(&target)
            .status()
            .await
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(folder.join(file.name));
        if !unpacked.success() {
            return Err("The download could not be unpacked".into());
        }
    }
    std::fs::write(folder.join(READY), "").map_err(|e| e.to_string())?;
    if !installed(folder) {
        return Err("The download could not be unpacked".into());
    }
    Ok(())
}

/// Ties the program to VoxPlume: Windows ends it when VoxPlume ends, however
/// that happens.
#[cfg(target_os = "windows")]
pub(crate) fn end_with_us(child: &tokio::process::Child) -> Result<(), String> {
    use std::sync::OnceLock;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    static JOB: OnceLock<Option<isize>> = OnceLock::new();
    // SAFETY: the job handle is never closed while VoxPlume runs, and the
    // structure passed matches the size and class given.
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const _,
            std::mem::size_of_val(&limits) as u32,
        )
        .ok()?;
        Some(job.0 as isize)
    });
    let job = job.ok_or("Windows could not prepare the checker")?;
    let process = child.raw_handle().ok_or("The checker stopped at once")?;
    // SAFETY: both handles are open.
    unsafe { AssignProcessToJobObject(HANDLE(job as *mut _), HANDLE(process as *mut _)) }
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn end_with_us(_child: &tokio::process::Child) -> Result<(), String> {
    Ok(())
}

async fn start(folder: &Path) -> Result<Server, String> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|socket| socket.local_addr())
        .map_err(|e| e.to_string())?
        .port();
    // Without --public it accepts connections from this PC only.
    let mut child = hidden(java(folder))
        .current_dir(home(folder))
        .args(["-Xms64m", "-Xmx1g", "-cp", "languagetool-server.jar"])
        .args(["org.languagetool.server.HTTPServer", "--port"])
        .arg(port.to_string())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("LanguageTool did not start: {e}"))?;
    end_with_us(&child)?;
    let base = format!("http://127.0.0.1:{port}/v2");
    let client = client(5)?;
    let started = Instant::now();
    loop {
        let ready = client.get(format!("{base}/languages")).send().await;
        if ready.is_ok_and(|reply| reply.status().is_success()) {
            break;
        }
        if child.try_wait().ok().flatten().is_some() || started.elapsed().as_secs() > 60 {
            return Err("LanguageTool did not start".into());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    if !child
        .id()
        .is_some_and(|pid| crate::local_port::owned_by(port, pid))
    {
        return Err("Another program answered in place of LanguageTool".into());
    }
    Ok(Server {
        child,
        port,
        base,
        used: Instant::now(),
    })
}

/// Stops the program, so its memory and files are free.
pub fn stop() {
    if let Ok(mut server) = SERVER.try_lock() {
        // Dropping the child ends it.
        *server = None;
    }
}

/// LanguageTool only checks spelling for these with a country named.
fn named(language: Option<&str>) -> &str {
    match language {
        None => "auto",
        Some("en") => "en-US",
        Some("de") => "de-DE",
        Some("pt") => "pt-PT",
        Some("ca") => "ca-ES",
        Some(other) => other,
    }
}

pub async fn check(
    folder: &Path,
    text: &str,
    language: Option<&str>,
) -> Result<Vec<Issue>, String> {
    if !installed(folder) {
        return Err("Download this pack first".into());
    }
    let mut server = SERVER.lock().await;
    // Running, and still the one holding its port.
    let running = server.as_mut().is_some_and(|s| {
        matches!(s.child.try_wait(), Ok(None))
            && s.child
                .id()
                .is_some_and(|pid| crate::local_port::owned_by(s.port, pid))
    });
    if !running {
        *server = Some(start(folder).await?);
    }
    let current = server.as_mut().expect("started above");
    let failed = |e: reqwest::Error| format!("LanguageTool did not answer: {e}");
    let language = named(language);
    let mut form = vec![("text", text), ("language", language)];
    // Only allowed while it detects the language itself.
    if language == "auto" {
        form.push(("preferredVariants", "en-US"));
    }
    let reply: serde_json::Value = client(60)?
        .post(format!("{}/check", current.base))
        .form(&form)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(failed)?
        .json()
        .await
        .map_err(failed)?;
    current.used = Instant::now();
    drop(server);
    tauri::async_runtime::spawn(async {
        tokio::time::sleep(IDLE).await;
        let mut server = SERVER.lock().await;
        if server.as_ref().is_some_and(|s| s.used.elapsed() >= IDLE) {
            *server = None;
        }
    });
    Ok(issues(text, &reply))
}

/// LanguageTool counts positions the way the page does (UTF-16).
fn issues(text: &str, reply: &serde_json::Value) -> Vec<Issue> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let Some(matches) = reply["matches"].as_array() else {
        return Vec::new();
    };
    matches
        .iter()
        .filter_map(|found| {
            let start = found["offset"].as_u64()? as usize;
            let length = found["length"].as_u64()? as usize;
            let part = units.get(start..start.checked_add(length)?)?;
            let rule = &found["rule"];
            let kind = kind_of(
                rule["category"]["id"].as_str().unwrap_or_default(),
                rule["issueType"].as_str().unwrap_or_default(),
            );
            Some(Issue {
                kind,
                rule: if kind == Kind::Spelling {
                    String::new()
                } else {
                    rule["id"].as_str().unwrap_or_default().into()
                },
                start: start as u32,
                length: length as u32,
                found: String::from_utf16(part).ok()?,
                message: found["message"].as_str().unwrap_or_default().into(),
                suggestions: found["replacements"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|r| r["value"].as_str().map(String::from))
                    .take(5)
                    .collect(),
            })
        })
        .collect()
}

fn kind_of(category: &str, issue: &str) -> Kind {
    match (category, issue) {
        ("TYPOS", _) | (_, "misspelling") => Kind::Spelling,
        ("GRAMMAR" | "CONFUSED_WORDS", _) | (_, "grammar") => Kind::Grammar,
        ("STYLE" | "REDUNDANCY" | "PLAIN_ENGLISH", _) | (_, "style" | "locale-violation") => {
            Kind::Style
        }
        _ => Kind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_become_marks_at_the_right_place() {
        let reply = serde_json::json!({"matches": [
            {"offset": 3, "length": 4, "message": "Spelling",
             "replacements": [{"value": "nice"}]},
            {"offset": 40, "length": 4, "replacements": []},
        ]});
        let found = issues("😀 nise day", &reply);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].found, "nise");
        assert_eq!(found[0].suggestions, ["nice"]);
    }

    /// Run by hand with VOXPLUME_LT set to a folder; downloads nothing when the
    /// pack is already there.
    #[tokio::test]
    #[ignore]
    async fn the_real_checker_answers() {
        let folder = PathBuf::from(std::env::var("VOXPLUME_LT").unwrap());
        if !installed(&folder) {
            download(&folder).await.unwrap();
        }
        for text in [
            "I am agree with you, its a good idea.",
            "I have been working here since three years.",
            "Je vais à la plage demain avec mes ami.",
        ] {
            let started = Instant::now();
            let found = check(&folder, text, None).await.unwrap();
            let marks: Vec<String> = found
                .iter()
                .map(|i| format!("{} > {:?}", i.found, i.suggestions.first()))
                .collect();
            println!("{:?} {text:?}: {marks:?}", started.elapsed());
        }
        stop();
    }
}
