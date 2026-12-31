//! Checking packs: what each one catches, fetching them, and checking a text.
//! Words saved in the user's list are never marked.

use crate::settings::get_settings;
use harper_core::linting::{LintGroup, LintKind, Suggestion};
use harper_core::spell::{Dictionary as _, FstDictionary};
use harper_core::{Dialect, Document};
use serde::Serialize;
use specta::Type;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// Longest text checked in one go.
const MAX_CHARS: usize = 20_000;
const MAX_ISSUES: usize = 200;
/// Suggesting is slow, so only the first misspellings get suggestions.
const MAX_SUGGESTED: usize = 40;

const WOOORM: &str = "https://raw.githubusercontent.com/wooorm/dictionaries/8cfea406b505e4d7df52d5a19bce525df98c54ab/dictionaries";
const LIBREOFFICE: &str = "https://raw.githubusercontent.com/LibreOffice/dictionaries/79195b017e6d70151337856c59e7d13d311d6630/ar";

/// Where one file of a pack comes from, its saved name and its exact size.
type Source = (&'static str, &'static str, u64);

struct Entry {
    id: &'static str,
    name: &'static str,
    language: &'static str,
    checks: &'static str,
    licence: &'static str,
    /// What else the computer needs; empty for nothing.
    needs: &'static str,
    engine: Engine,
}

enum Engine {
    /// Built into the app.
    Harper(Dialect),
    Spelling(&'static str, [Source; 3]),
    /// LanguageTool, run as its own program.
    LanguageTool,
    /// The small text model; its changes are offered one by one.
    Model,
}

const fn wooorm(
    id: &'static str,
    name: &'static str,
    language: &'static str,
    licence: &'static str,
    path: &'static str,
    sizes: [u64; 3],
) -> Entry {
    Entry {
        id,
        name,
        language,
        checks: "Spelling",
        licence,
        needs: "",
        engine: Engine::Spelling(
            path,
            [
                ("index.aff", "words.aff", sizes[0]),
                ("index.dic", "words.dic", sizes[1]),
                ("license", "LICENSE.txt", sizes[2]),
            ],
        ),
    }
}

const fn built_in(id: &'static str, language: &'static str, dialect: Dialect) -> Entry {
    Entry {
        id,
        name: "Harper",
        language,
        checks: "Spelling, grammar, some style",
        licence: "Apache-2.0",
        needs: "",
        engine: Engine::Harper(dialect),
    }
}

const CATALOG: &[Entry] = &[
    built_in("harper-us", "English (US)", Dialect::American),
    built_in("harper-gb", "English (UK)", Dialect::British),
    wooorm(
        "en-us",
        "Dictionary",
        "English (US)",
        "MIT and BSD",
        "en",
        [3086, 551762, 15731],
    ),
    wooorm(
        "en-gb",
        "Dictionary",
        "English (UK)",
        "MIT and BSD",
        "en-GB",
        [3086, 552106, 15739],
    ),
    wooorm(
        "fr",
        "Dictionary",
        "French",
        "MPL-2.0",
        "fr",
        [199870, 1229133, 2758],
    ),
    wooorm(
        "es",
        "Dictionary",
        "Spanish",
        "GPL-3.0, LGPL-3.0 or MPL-1.1",
        "es",
        [167135, 706202, 2596],
    ),
    wooorm(
        "de",
        "Dictionary",
        "German",
        "GPL-2.0 or GPL-3.0",
        "de",
        [19199, 1118194, 760],
    ),
    wooorm(
        "it",
        "Dictionary",
        "Italian",
        "GPL-3.0",
        "it",
        [70020, 1295754, 38596],
    ),
    wooorm(
        "nl",
        "Dictionary",
        "Dutch",
        "BSD-3-Clause or CC-BY-3.0",
        "nl",
        [46732, 2489166, 25817],
    ),
    wooorm(
        "pt",
        "Dictionary",
        "Portuguese",
        "LGPL-3.0 or MPL-2.0",
        "pt",
        [979789, 4477692, 1461],
    ),
    wooorm(
        "ru",
        "Dictionary",
        "Russian",
        "BSD-3-Clause",
        "ru",
        [71236, 3473191, 1886],
    ),
    wooorm(
        "pl",
        "Dictionary",
        "Polish",
        "GPL, LGPL or MPL",
        "pl",
        [268824, 4683579, 2138],
    ),
    wooorm(
        "uk",
        "Dictionary",
        "Ukrainian",
        "GPL-3.0",
        "uk",
        [203292, 8493094, 35142],
    ),
    wooorm(
        "cs",
        "Dictionary",
        "Czech",
        "GPL-2.0",
        "cs",
        [112714, 3648134, 48038],
    ),
    wooorm(
        "sk",
        "Dictionary",
        "Slovak",
        "GPL, LGPL or MPL",
        "sk",
        [99298, 3502147, 822],
    ),
    wooorm(
        "sl",
        "Dictionary",
        "Slovenian",
        "GPL-3.0 or LGPL-2.1",
        "sl",
        [15054, 3084448, 2076],
    ),
    wooorm(
        "hr",
        "Dictionary",
        "Croatian",
        "LGPL-2.1 or SISSL",
        "hr",
        [96099, 732589, 153],
    ),
    wooorm(
        "sr",
        "Dictionary",
        "Serbian",
        "GPL, LGPL, MPL or CC-BY-SA",
        "sr",
        [1296, 4447970, 1412],
    ),
    wooorm(
        "bg",
        "Dictionary",
        "Bulgarian",
        "GPL, LGPL or MPL",
        "bg",
        [58189, 1566242, 3516],
    ),
    wooorm(
        "mk",
        "Dictionary",
        "Macedonian",
        "GPL-3.0",
        "mk",
        [181552, 2279845, 36073],
    ),
    wooorm(
        "ro",
        "Dictionary",
        "Romanian",
        "GPL, LGPL or MPL",
        "ro",
        [55040, 2202394, 1633],
    ),
    wooorm(
        "hu",
        "Dictionary",
        "Hungarian",
        "GPL, LGPL or MPL",
        "hu",
        [807888, 3153800, 6919],
    ),
    wooorm(
        "el",
        "Dictionary",
        "Greek",
        "GPL, LGPL or MPL",
        "el",
        [20058, 19421967, 2238],
    ),
    wooorm(
        "tr",
        "Dictionary",
        "Turkish",
        "MIT",
        "tr",
        [240814, 9117192, 1086],
    ),
    wooorm(
        "he",
        "Dictionary",
        "Hebrew",
        "AGPL-3.0",
        "he",
        [78883, 5688111, 461],
    ),
    wooorm(
        "fa",
        "Dictionary",
        "Persian",
        "Apache-2.0",
        "fa",
        [5440, 2575990, 582],
    ),
    wooorm(
        "sv",
        "Dictionary",
        "Swedish",
        "LGPL-3.0",
        "sv",
        [18581, 2344199, 378],
    ),
    wooorm(
        "da",
        "Dictionary",
        "Danish",
        "GPL, LGPL or MPL",
        "da",
        [81584, 3719300, 787],
    ),
    wooorm(
        "nb",
        "Dictionary",
        "Norwegian",
        "GPL-2.0",
        "nb",
        [17381, 5349724, 284],
    ),
    wooorm(
        "is",
        "Dictionary",
        "Icelandic",
        "CC-BY-SA-3.0",
        "is",
        [309734, 2454138, 34801],
    ),
    wooorm(
        "lt",
        "Dictionary",
        "Lithuanian",
        "BSD-3-Clause",
        "lt",
        [99714, 1181184, 1520],
    ),
    wooorm(
        "lv",
        "Dictionary",
        "Latvian",
        "LGPL-2.1",
        "lv",
        [130475, 1844831, 4887],
    ),
    wooorm(
        "ca",
        "Dictionary",
        "Catalan",
        "GPL-2.0 or LGPL-2.1",
        "ca",
        [49922, 2876608, 219],
    ),
    wooorm(
        "gl",
        "Dictionary",
        "Galician",
        "GPL-3.0",
        "gl",
        [1159910, 8636406, 35147],
    ),
    wooorm(
        "ga",
        "Dictionary",
        "Irish",
        "GPL-2.0",
        "ga",
        [20537, 1582329, 19096],
    ),
    wooorm(
        "cy",
        "Dictionary",
        "Welsh",
        "LGPL-3.0",
        "cy",
        [7489, 888651, 1439],
    ),
    wooorm(
        "eo",
        "Dictionary",
        "Esperanto",
        "GPL-2.0",
        "eo",
        [16322, 382137, 18011],
    ),
    wooorm(
        "hy",
        "Dictionary",
        "Armenian",
        "GPL, LGPL or MPL",
        "hy",
        [25543, 2210856, 353],
    ),
    wooorm(
        "ka",
        "Dictionary",
        "Georgian",
        "MIT",
        "ka",
        [63577, 3884579, 1036],
    ),
    wooorm(
        "mn",
        "Dictionary",
        "Mongolian",
        "LPPL-1.3c",
        "mn",
        [490281, 17417591, 1640],
    ),
    wooorm(
        "ne",
        "Dictionary",
        "Nepali",
        "LGPL-2.1",
        "ne",
        [69405, 876717, 749],
    ),
    wooorm(
        "vi",
        "Dictionary",
        "Vietnamese",
        "GPL-2.0",
        "vi",
        [1081, 39858, 456],
    ),
    wooorm(
        "ko",
        "Dictionary",
        "Korean",
        "GPL, LGPL or MPL",
        "ko",
        [11094418, 2864525, 2598],
    ),
    wooorm(
        "en-au",
        "Dictionary",
        "English (Australia)",
        "MIT and BSD",
        "en-AU",
        [3086, 554336, 15731],
    ),
    wooorm(
        "en-ca",
        "Dictionary",
        "English (Canada)",
        "MIT and BSD",
        "en-CA",
        [3086, 551583, 15731],
    ),
    wooorm(
        "de-at",
        "Dictionary",
        "German (Austria)",
        "GPL-2.0 or GPL-3.0",
        "de-AT",
        [19199, 1121822, 760],
    ),
    wooorm(
        "de-ch",
        "Dictionary",
        "German (Switzerland)",
        "GPL-2.0 or GPL-3.0",
        "de-CH",
        [19199, 1119710, 760],
    ),
    wooorm(
        "pt-pt",
        "Dictionary",
        "Portuguese (Portugal)",
        "GPL, LGPL or MPL",
        "pt-PT",
        [95089, 1475328, 1148],
    ),
    wooorm(
        "es-mx",
        "Dictionary",
        "Spanish (Mexico)",
        "GPL, LGPL or MPL",
        "es-MX",
        [158014, 714044, 2596],
    ),
    Entry {
        id: "ar",
        name: "Dictionary (Ayaspell)",
        language: "Arabic",
        checks: "Spelling",
        licence: "GPL, LGPL or MPL",
        needs: "",
        engine: Engine::Spelling(
            "",
            [
                ("ar.aff", "words.aff", 86949),
                ("ar.dic", "words.dic", 7217161),
                ("COPYING.txt", "LICENSE.txt", 532),
            ],
        ),
    },
    Entry {
        id: "smart",
        name: "Smart suggestions (text model)",
        language: "English (tested)",
        checks: "Grammar and wrong words, offered one by one",
        licence: "Apache-2.0 model, MIT runner",
        needs: "about 3 GB of memory while checking",
        engine: Engine::Model,
    },
    Entry {
        id: "languagetool",
        name: "LanguageTool",
        language: "Many languages",
        checks: "Grammar, style, spelling",
        licence: "LGPL-2.1",
        needs: "about 0.5 GB of memory, freed after 5 minutes unused",
        engine: Engine::LanguageTool,
    },
];

/// One line of the catalogue, as the page shows it.
#[derive(Debug, Clone, Serialize, Type)]
pub struct Pack {
    pub id: String,
    /// The language it checks, "en"; empty for packs not tied to one.
    pub code: String,
    pub name: String,
    pub language: String,
    pub checks: String,
    pub licence: String,
    pub needs: String,
    /// Download size; 0 for a pack built into the app.
    pub size_kb: u32,
    pub built_in: bool,
    /// VoxPlume can run it.
    pub supported: bool,
    pub installed: bool,
}

/// What sort of mistake it is; each has its own underline colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Spelling,
    Grammar,
    Style,
    Other,
}

fn kind_of(lint: LintKind) -> Kind {
    match lint {
        LintKind::Spelling | LintKind::Typo => Kind::Spelling,
        LintKind::Agreement
        | LintKind::Grammar
        | LintKind::BoundaryError
        | LintKind::Eggcorn
        | LintKind::Malapropism
        | LintKind::Nonstandard
        | LintKind::Usage => Kind::Grammar,
        LintKind::Enhancement
        | LintKind::Readability
        | LintKind::Redundancy
        | LintKind::Repetition
        | LintKind::Regionalism
        | LintKind::Style
        | LintKind::WordChoice => Kind::Style,
        _ => Kind::Other,
    }
}

/// A mistake found in a text. `start` and `length` count UTF-16 units, as the
/// page does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Issue {
    pub kind: Kind,
    /// Names the rule, so it can be turned off; empty for spelling.
    pub rule: String,
    pub start: u32,
    pub length: u32,
    pub found: String,
    pub message: String,
    pub suggestions: Vec<String>,
}

fn entry(id: &str) -> Result<&'static Entry, String> {
    CATALOG
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| "Unknown pack".to_string())
}

/// The language a pack checks: "de-ch" and "harper-gb" give "de" and "en".
fn code_of(id: &str) -> &str {
    match id {
        "smart" | "languagetool" => "",
        id if id.starts_with("harper") => "en",
        id => id.split('-').next().unwrap_or(id),
    }
}

/// The smart pack's folder, when it is downloaded.
pub(crate) fn smart_pack(app: &AppHandle) -> Option<PathBuf> {
    let folder = packs_dir(app).ok()?.join("smart");
    crate::checking_model::installed(&folder).then_some(folder)
}

fn packs_dir(app: &AppHandle) -> Result<PathBuf, String> {
    crate::portable::app_data_dir(app)
        .map(|dir| dir.join("checking"))
        .map_err(|e| e.to_string())
}

fn complete(folder: &Path, files: &[Source; 3]) -> bool {
    files.iter().all(|(_, saved, size)| {
        std::fs::metadata(folder.join(saved)).is_ok_and(|file| file.len() == *size)
    })
}

#[tauri::command]
#[specta::specta]
pub fn list_checking_packs(app: AppHandle) -> Result<Vec<Pack>, String> {
    let dir = packs_dir(&app)?;
    Ok(CATALOG
        .iter()
        .map(|entry| {
            let (size_kb, built_in, supported, installed) = match &entry.engine {
                Engine::Harper(_) => (0, true, true, true),
                Engine::Spelling(_, files) => (
                    (files.iter().map(|file| file.2).sum::<u64>() / 1000) as u32,
                    false,
                    true,
                    complete(&dir.join(entry.id), files),
                ),
                Engine::LanguageTool => (
                    crate::languagetool::SIZE_KB,
                    false,
                    cfg!(target_os = "windows"),
                    crate::languagetool::installed(&dir.join(entry.id)),
                ),
                Engine::Model => (
                    crate::checking_model::SIZE_KB,
                    false,
                    cfg!(target_os = "windows"),
                    crate::checking_model::installed(&dir.join(entry.id)),
                ),
            };
            Pack {
                id: entry.id.into(),
                code: code_of(entry.id).into(),
                name: entry.name.into(),
                language: entry.language.into(),
                checks: entry.checks.into(),
                licence: entry.licence.into(),
                needs: entry.needs.into(),
                size_kb,
                built_in,
                supported,
                installed,
            }
        })
        .collect())
}

#[tauri::command]
#[specta::specta]
pub async fn download_checking_pack(app: AppHandle, id: String) -> Result<(), String> {
    let entry = entry(&id)?;
    if matches!(entry.engine, Engine::Model) {
        return crate::checking_model::download(&packs_dir(&app)?.join(entry.id), None).await;
    }
    if matches!(entry.engine, Engine::LanguageTool) {
        return crate::languagetool::download(&packs_dir(&app)?.join(entry.id)).await;
    }
    let Engine::Spelling(path, files) = &entry.engine else {
        return Err("This pack is not downloaded".into());
    };
    let base = if path.is_empty() {
        LIBREOFFICE.to_string()
    } else {
        format!("{WOOORM}/{path}")
    };
    let folder = packs_dir(&app)?.join(entry.id);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    for (remote, saved, size) in files {
        let bytes = client
            .get(format!("{base}/{remote}"))
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(|e| format!("Download failed: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Download failed: {e}"))?;
        if bytes.len() as u64 != *size {
            return Err("The downloaded file is not the expected one".into());
        }
        // Written beside, then renamed, so a half file is never used.
        let part = folder.join(format!("{saved}.part"));
        std::fs::write(&part, &bytes)
            .and_then(|()| std::fs::rename(&part, folder.join(saved)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The writing models to choose from.
#[tauri::command]
#[specta::specta]
pub fn list_writing_models(
    app: AppHandle,
) -> Result<Vec<crate::checking_model::WritingModel>, String> {
    Ok(crate::checking_model::list(&packs_dir(&app)?.join("smart")))
}

#[tauri::command]
#[specta::specta]
pub async fn download_writing_model(app: AppHandle, id: String) -> Result<(), String> {
    crate::checking_model::download(&packs_dir(&app)?.join("smart"), Some(&id)).await
}

#[tauri::command]
#[specta::specta]
pub fn remove_writing_model(app: AppHandle, id: String) -> Result<(), String> {
    crate::checking_model::remove(&packs_dir(&app)?.join("smart"), &id)
}

#[tauri::command]
#[specta::specta]
pub fn use_writing_model(app: AppHandle, id: String) -> Result<(), String> {
    crate::checking_model::choose(&packs_dir(&app)?.join("smart"), &id)
}

/// Stops the large download under way.
#[tauri::command]
#[specta::specta]
pub fn cancel_checking_download() {
    crate::checking_model::cancel();
}

/// Percent of the large download done.
#[tauri::command]
#[specta::specta]
pub fn checking_progress() -> u32 {
    crate::checking_model::progress()
}

#[tauri::command]
#[specta::specta]
pub fn delete_checking_pack(app: AppHandle, id: String) -> Result<(), String> {
    // Only a name from the catalogue ever reaches the disk.
    let entry = entry(&id)?;
    if matches!(entry.engine, Engine::LanguageTool) {
        // Its files cannot be removed while it runs.
        crate::languagetool::stop();
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let folder = packs_dir(&app)?.join(entry.id);
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn check_text(app: AppHandle, id: String, text: String) -> Result<Vec<Issue>, String> {
    if text.chars().count() > MAX_CHARS {
        return Err("The text is too long to check in one go".into());
    }
    let entry = entry(&id)?;
    let folder = packs_dir(&app)?.join(entry.id);
    let known: Vec<String> = crate::word_memory::unmarked(&get_settings(&app).words);
    if matches!(entry.engine, Engine::Model) {
        let mut issues = crate::checking_model::suggest(&folder, &text).await?;
        // A change may not take away a saved word.
        issues.retain(|issue| {
            !known.iter().any(|word| {
                issue.found.to_lowercase().contains(word.as_str())
                    && !issue.suggestions[0].to_lowercase().contains(word.as_str())
            })
        });
        return Ok(issues);
    }
    if matches!(entry.engine, Engine::LanguageTool) {
        let issues = crate::languagetool::check(&folder, &text, None).await?;
        return Ok(without_known(issues, &known));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let issues = match &entry.engine {
            Engine::Harper(dialect) => grammar(&text, *dialect),
            Engine::Spelling(_, files) => {
                if !complete(&folder, files) {
                    return Err("Download this pack first".into());
                }
                let read = |name| std::fs::read_to_string(folder.join(name));
                let aff = read("words.aff").map_err(|e| e.to_string())?;
                let dic = read("words.dic").map_err(|e| e.to_string())?;
                spelling(&text, &aff, &dic)?
            }
            Engine::Model | Engine::LanguageTool => {
                return Err("VoxPlume cannot run this pack yet".into())
            }
        };
        Ok(without_known(issues, &known))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Checks a text as typed, with the checker the user gave its language.
/// A choice is a pack id, with the variant for LanguageTool: "languagetool:en-GB".
pub(crate) async fn check_typed(app: &AppHandle, text: &str) -> Result<Vec<Issue>, String> {
    let chosen = get_settings(app).checkers;
    let built_in = |variant: &str| (variant.to_string(), None);
    let (id, language) = if chosen.is_empty() {
        // Nothing chosen yet: the best that is here.
        if language_tool_ready(app) {
            ("languagetool".to_string(), None)
        } else {
            built_in("harper-us")
        }
    } else {
        let mut codes: Vec<&str> = chosen.keys().map(String::as_str).collect();
        codes.sort_unstable();
        let Some(code) = crate::text_language::pick(text, &codes) else {
            return Ok(Vec::new());
        };
        match chosen[code].split_once(':') {
            Some(("languagetool", variant)) => {
                ("languagetool".to_string(), Some(variant.to_string()))
            }
            _ if chosen[code] == "languagetool" => {
                ("languagetool".to_string(), Some(code.to_string()))
            }
            _ => (chosen[code].clone(), None),
        }
    };
    if id == "languagetool" {
        let folder = packs_dir(app)?.join(&id);
        let known: Vec<String> = crate::word_memory::unmarked(&get_settings(app).words);
        let issues = crate::languagetool::check(&folder, text, language.as_deref()).await?;
        return Ok(without_known(issues, &known));
    }
    check_text(app.clone(), id, text.to_string()).await
}

/// Whether the LanguageTool pack is downloaded.
pub(crate) fn language_tool_ready(app: &AppHandle) -> bool {
    packs_dir(app).is_ok_and(|dir| crate::languagetool::installed(&dir.join("languagetool")))
}

/// Spelling help for one word: `None` when it is spelled right. Uses the
/// saved words, the built-in English list and every downloaded dictionary.
pub(crate) fn word_help(app: &AppHandle, word: &str) -> Option<Vec<String>> {
    let plain = word.replace('’', "'");
    let saved = get_settings(app).words;
    if saved
        .iter()
        .any(|w| !w.may_mark && w.word.eq_ignore_ascii_case(&plain))
    {
        return None;
    }
    let dictionaries: Vec<spellbook::Dictionary> = packs_dir(app)
        .ok()
        .into_iter()
        .flat_map(|packs| {
            CATALOG.iter().filter_map(move |entry| {
                let Engine::Spelling(_, files) = &entry.engine else {
                    return None;
                };
                let folder = packs.join(entry.id);
                if !complete(&folder, files) {
                    return None;
                }
                let aff = std::fs::read_to_string(folder.join("words.aff")).ok()?;
                let dic = std::fs::read_to_string(folder.join("words.dic")).ok()?;
                spellbook::Dictionary::new(&aff, &dic).ok()
            })
        })
        .collect();
    help_from(&plain, &dictionaries)
}

fn help_from(word: &str, dictionaries: &[spellbook::Dictionary]) -> Option<Vec<String>> {
    if dictionaries.iter().any(|d| d.check(word)) {
        return None;
    }
    // Harper also marks a missing capital, which is not a spelling mistake.
    let mut found: Vec<String> = Vec::new();
    let offered: Vec<String> = grammar(word, Dialect::American)
        .into_iter()
        .flat_map(|issue| issue.suggestions)
        .filter(|suggestion| !suggestion.is_empty())
        .collect();
    // The same word with a capital means it is a name written in lower case.
    if offered
        .iter()
        .any(|s| s != word && s.eq_ignore_ascii_case(word))
    {
        return None;
    }
    let wrong: Vec<String> = offered.into_iter().filter(|s| s != word).collect();
    if wrong.is_empty() && dictionaries.is_empty() {
        return None;
    }
    if wrong.is_empty() && FstDictionary::curated().contains_word_str(word) {
        return None;
    }
    let mut lists = vec![wrong];
    for dictionary in dictionaries {
        let mut suggestions = Vec::new();
        dictionary.suggest(word, &mut suggestions);
        lists.push(suggestions);
    }
    // The best of each list first.
    for rank in 0..5 {
        for list in &lists {
            if let Some(word) = list.get(rank) {
                if !found.contains(word) && found.len() < 7 {
                    found.push(word.clone());
                }
            }
        }
    }
    Some(found)
}

/// Drops marks on anything the user saved as a word.
fn without_known(mut issues: Vec<Issue>, known: &[String]) -> Vec<Issue> {
    issues.retain(|issue| {
        let found = issue.found.to_lowercase();
        !known
            .iter()
            .any(|word| *word == found || word.split_whitespace().any(|part| part == found))
    });
    issues.truncate(MAX_ISSUES);
    issues
}

fn utf16_len(chars: &[char]) -> u32 {
    chars.iter().map(|c| c.len_utf16() as u32).sum()
}

fn grammar(text: &str, dialect: Dialect) -> Vec<Issue> {
    let chars: Vec<char> = text.chars().collect();
    let mut linter = LintGroup::new_curated(FstDictionary::curated(), dialect);
    // Each finding keeps its rule's own name, which holds none of the text.
    let mut lints: Vec<_> = linter
        .organized_lints(&Document::new_plain_english_curated(text))
        .into_iter()
        .flat_map(|(rule, lints)| lints.into_iter().map(move |lint| (rule.clone(), lint)))
        .collect();
    // Two rules often meet on one word; the more serious one is kept.
    lints.sort_by_key(|(_, lint)| (lint.span.start, kind_of(lint.lint_kind) as u8));
    lints
        .into_iter()
        .filter(|(_, lint)| lint.span.start <= lint.span.end && lint.span.end <= chars.len())
        .map(|(rule, lint)| {
            let found: String = chars[lint.span.start..lint.span.end].iter().collect();
            let suggestions = lint
                .suggestions
                .iter()
                .take(5)
                .map(|suggestion| match suggestion {
                    Suggestion::ReplaceWith(new) => new.iter().collect(),
                    Suggestion::InsertAfter(new) => {
                        format!("{found}{}", new.iter().collect::<String>())
                    }
                    Suggestion::Remove => String::new(),
                })
                .collect();
            let kind = kind_of(lint.lint_kind);
            Issue {
                kind,
                rule: if kind == Kind::Spelling {
                    String::new()
                } else {
                    rule
                },
                start: utf16_len(&chars[..lint.span.start]),
                length: utf16_len(&chars[lint.span.start..lint.span.end]),
                found,
                message: lint.message,
                suggestions,
            }
        })
        .fold(Vec::new(), join_overlapping)
}

/// Two rules often meet on one word: one mark, with the ideas of both.
fn join_overlapping(mut marks: Vec<Issue>, next: Issue) -> Vec<Issue> {
    match marks.last_mut() {
        Some(last) if next.start < last.start + last.length => {
            for idea in next.suggestions {
                if !last.suggestions.contains(&idea) && next.start == last.start {
                    last.suggestions.push(idea);
                }
            }
        }
        _ => marks.push(next),
    }
    marks
}

/// Letters, plus the marks written on Arabic letters.
fn is_letter(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\u{064B}'..='\u{065F}' | '\u{0300}'..='\u{036F}')
}

/// The words of a text with where each starts, in characters. Numbers,
/// addresses and file names are left out.
fn words(chars: &[char]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at].is_whitespace() {
            at += 1;
            continue;
        }
        let end = (at..chars.len())
            .find(|&i| chars[i].is_whitespace())
            .unwrap_or(chars.len());
        let chunk = &chars[at..end];
        let address = chunk.windows(3).any(|w| w == [':', '/', '/'])
            || chunk.contains(&'@')
            || chunk.windows(3).any(|w| {
                is_letter(w[0]) && matches!(w[1], '.' | '_' | '\\' | '/') && is_letter(w[2])
            });
        let mut i = at;
        while !address && i < end {
            if !chars[i].is_alphanumeric() {
                i += 1;
                continue;
            }
            let mut stop = i;
            while stop < end
                && (is_letter(chars[stop])
                    || chars[stop].is_numeric()
                    || (matches!(chars[stop], '\'' | '’' | '-')
                        && stop + 1 < end
                        && is_letter(chars[stop + 1])))
            {
                stop += 1;
            }
            if !chars[i..stop].iter().any(|c| c.is_numeric()) {
                found.push((i, stop));
            }
            i = stop.max(i + 1);
        }
        at = end;
    }
    found
}

fn spelling(text: &str, aff: &str, dic: &str) -> Result<Vec<Issue>, String> {
    let dictionary = spellbook::Dictionary::new(aff, dic)
        .map_err(|e| format!("The dictionary cannot be read: {e}"))?;
    let chars: Vec<char> = text.chars().collect();
    let mut issues = Vec::new();
    for (start, end) in words(&chars) {
        let found: String = chars[start..end].iter().collect();
        let plain = found.replace('’', "'");
        if dictionary.check(&plain) || plain.split('-').all(|part| dictionary.check(part)) {
            continue;
        }
        let mut suggestions = Vec::new();
        if issues.len() < MAX_SUGGESTED {
            dictionary.suggest(&plain, &mut suggestions);
            suggestions.truncate(5);
        }
        issues.push(Issue {
            kind: Kind::Spelling,
            rule: String::new(),
            start: utf16_len(&chars[..start]),
            length: utf16_len(&chars[start..end]),
            found,
            message: "Not in the dictionary".into(),
            suggestions,
        });
        if issues.len() >= MAX_ISSUES {
            break;
        }
    }
    Ok(issues)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run by hand with VOXPLUME_LT and VOXPLUME_SENTENCES set: compares what
    /// each free checker, and both together, make of the same sentences.
    #[tokio::test]
    #[ignore]
    async fn which_checkers_help() {
        let folder = std::path::PathBuf::from(std::env::var("VOXPLUME_LT").unwrap());
        let file = std::env::var("VOXPLUME_SENTENCES").unwrap();
        let apply = |text: &str, issues: &[Issue]| {
            let mut units: Vec<u16> = text.encode_utf16().collect();
            let mut order: Vec<&Issue> = issues.iter().collect();
            order.sort_by_key(|i| std::cmp::Reverse(i.start));
            let mut done = u32::MAX;
            for i in order {
                if let Some(new) = i.suggestions.first() {
                    // Two marks on the same words: only the later one applies.
                    if i.start + i.length <= done {
                        let end = (i.start + i.length) as usize;
                        units.splice(i.start as usize..end, new.encode_utf16());
                        done = i.start;
                    }
                }
            }
            String::from_utf16_lossy(&units)
        };
        for line in std::fs::read_to_string(file).unwrap().lines() {
            let (mark, text) = line.split_once('\t').unwrap();
            let tool = crate::languagetool::check(&folder, text, None)
                .await
                .unwrap();
            let harper = grammar(text, Dialect::American);
            let mut both = tool.clone();
            for issue in &harper {
                let apart = |o: &Issue| {
                    issue.start + issue.length <= o.start || o.start + o.length <= issue.start
                };
                if both.iter().all(apart) {
                    both.push(issue.clone());
                }
            }
            println!("{mark} {text}");
            println!("  L {}", apply(text, &tool));
            println!("  H {}", apply(text, &harper));
            println!("  B {}", apply(text, &both));
            // With VOXPLUME_PACK set: what the text model adds to LanguageTool.
            if let Ok(pack) = std::env::var("VOXPLUME_PACK") {
                let started = std::time::Instant::now();
                match crate::checking_model::suggest(pack.as_ref(), text).await {
                    Ok(model) => {
                        let mut more = tool.clone();
                        for issue in model.clone() {
                            let apart = |o: &Issue| {
                                issue.start + issue.length <= o.start
                                    || o.start + o.length <= issue.start
                            };
                            if tool.iter().all(apart) {
                                more.push(issue);
                            }
                        }
                        println!("  M {}", apply(text, &model));
                        println!("  C {}", apply(text, &more));
                    }
                    Err(e) => println!("  M refused: {e}"),
                }
                println!("  T {:?}", started.elapsed());
            }
        }
        crate::languagetool::stop();
    }

    const AFF: &str = "SET UTF-8\n";
    const DIC: &str = "6\nthe\ncat\nsat\nl'homme\nété\nwell\n";

    fn found(issues: &[Issue]) -> Vec<&str> {
        issues.iter().map(|issue| issue.found.as_str()).collect()
    }

    #[test]
    fn only_unknown_words_are_marked() {
        let issues = spelling("The cat szt, été well-sat.", AFF, DIC).unwrap();
        assert_eq!(found(&issues), ["szt"]);
    }

    #[test]
    fn numbers_addresses_and_files_are_not_words() {
        let text = "1,450 3rd me@mail.com https://a.bc/d notes.txt C:\\x\\y l’homme";
        assert_eq!(spelling(text, AFF, DIC).unwrap(), []);
    }

    #[test]
    fn positions_count_as_the_page_counts_them() {
        let issues = spelling("😀 été zzz", AFF, DIC).unwrap();
        assert_eq!((issues[0].start, issues[0].length), (7, 3));
    }

    #[test]
    fn a_saved_word_is_never_marked() {
        let issues = spelling("the Zorblat cat qux", AFF, DIC).unwrap();
        let known = vec!["zorblat".to_string()];
        assert_eq!(found(&without_known(issues, &known)), ["qux"]);
    }

    #[test]
    fn one_wrong_word_gets_suggestions_and_a_right_one_none() {
        let help = help_from("buyed", &[]).expect("a mistake");
        assert!(help
            .iter()
            .any(|w| w == "bought" || w == "buyer" || w == "buyed"));
        assert_eq!(help_from("market", &[]), None);
        assert_eq!(help_from("london", &[]), None);
    }

    #[test]
    fn harper_finds_a_grammar_mistake() {
        let issues = grammar("This is an test.", Dialect::American);
        assert!(
            issues
                .iter()
                .any(|issue| issue.found == "an" && issue.suggestions.iter().any(|fix| fix == "a")),
            "{issues:?}"
        );
        assert_eq!(grammar("The cat sat on the mat.", Dialect::American), []);
    }

    #[test]
    fn every_pack_has_its_own_id_and_only_known_ones_are_used() {
        let mut ids: Vec<_> = CATALOG.iter().map(|entry| entry.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CATALOG.len());
        assert!(entry("../..").is_err());
    }
}
