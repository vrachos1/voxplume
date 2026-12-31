//! Small, predictable clean-ups of what was said. Each one only acts on a
//! pattern that is hard to mean literally; History keeps the text as heard.

use once_cell::sync::Lazy;
use regex::{Captures, Regex};

/// "new line" said on its own, between pauses the model wrote as punctuation.
/// "A new line of products" has no punctuation around it and stays.
static BREAKS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(concat!(
        r"(?i)(?P<before>^|[.,;:!?…])[ \t]*",
        r"(?:(?P<paragraph>new paragraph|nouveau paragraphe)|new line|newline|à la ligne)",
        r"[ \t]*(?P<after>[.,;:!?…]|$)",
    ))
    .expect("break pattern is valid")
});

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The command said last of all, when the model wrote no punctuation before it.
static LAST_BREAK: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)(?P<word>[\p{L}']+)[ \t]+(?:(?P<paragraph>new paragraph)|new line|newline)[ \t]*[.!?…]?[ \t]*$",
    )
    .expect("last break pattern is valid")
});

/// After one of these, "new line" is something being talked about.
const BEFORE_A_NOUN: [&str; 20] = [
    "a", "an", "the", "our", "your", "my", "his", "her", "their", "its", "this", "that", "one",
    "another", "every", "each", "some", "any", "no", "of",
];

/// Puts the unpunctuated command at the end in the punctuated form.
fn last_break(text: &str) -> String {
    let Some(found) = LAST_BREAK.captures(text) else {
        return text.to_string();
    };
    let word = &found["word"];
    if BEFORE_A_NOUN.contains(&word.to_lowercase().as_str()) {
        return text.to_string();
    }
    let command = if found.name("paragraph").is_some() {
        "new paragraph"
    } else {
        "new line"
    };
    let end = found.name("word").expect("the word is required").end();
    format!("{}. {command}", &text[..end])
}

pub fn spoken_breaks(text: &str) -> String {
    let mut done = String::new();
    let mut rest = last_break(text);
    let mut broke = false;
    loop {
        let Some(found) = BREAKS.captures(&rest) else {
            break;
        };
        let whole = found.get(0).expect("a match has a whole");
        let before = &found["before"];
        done.push_str(&rest[..whole.start()]);
        // A comma before the command belonged to the pause, not the sentence.
        if !matches!(before, "," | ";" | ":") {
            done.push_str(before);
        }
        done.push_str(if found.name("paragraph").is_some() {
            "\n\n"
        } else {
            "\n"
        });
        rest = capitalise(rest[whole.end()..].trim_start());
        broke = true;
    }
    if !broke {
        return text.to_string();
    }
    done.push_str(&rest);
    done
}

const WEEKDAY: &str = "monday|tuesday|wednesday|thursday|friday|saturday|sunday|lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche";
const MONTH: &str = "january|february|march|april|june|july|august|september|october|november|december|janvier|février|mars|avril|juin|juillet|août|septembre|octobre|novembre|décembre";
const NUMBER: &str = r"\d+(?:[.,:]\d+)*";

/// "Tuesday, no, Wednesday": only days, months and numbers, where the second
/// one can only replace the first.
static CORRECTIONS: Lazy<Vec<Regex>> = Lazy::new(|| {
    let marker =
        r"(?:no sorry|no wait|no|sorry|i mean|or rather|non pardon|non|pardon|plutôt|je veux dire)";
    [WEEKDAY, MONTH, NUMBER]
        .iter()
        .map(|kind| {
            Regex::new(&format!(
                r"(?i)\b(?:{kind})\s*(?:,|…|—|\.\.\.)\s*{marker}\s*[,…—]?\s*\b(?P<kept>{kind})\b"
            ))
            .expect("correction pattern is valid")
        })
        .collect()
});

pub fn self_corrections(text: &str) -> String {
    CORRECTIONS.iter().fold(text.to_string(), |text, pattern| {
        let mut current = text;
        // Again while it changes: "3, no, 4, no, 5".
        loop {
            let next = pattern
                .replace_all(&current, |found: &Captures| found["kept"].to_string())
                .into_owned();
            if next == current {
                break current;
            }
            current = next;
        }
    })
}

/// Names whose capitals the model often gets wrong. Only ones that are not
/// also everyday words.
const TECH_NAMES: &[&str] = &[
    "AirPods",
    "ChatGPT",
    "DevOps",
    "Figma",
    "GitHub",
    "GitLab",
    "JavaScript",
    "JSON",
    "LinkedIn",
    "macOS",
    "MongoDB",
    "MySQL",
    "OpenAI",
    "PayPal",
    "PostgreSQL",
    "PowerPoint",
    "PowerShell",
    "TikTok",
    "TypeScript",
    "WhatsApp",
    "WordPress",
    "YouTube",
    "iPad",
    "iPhone",
];

static TECH: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(r"(?i)\b(?:{})\b", TECH_NAMES.join("|"))).expect("name pattern is valid")
});

pub fn tech_names(text: &str) -> String {
    TECH.replace_all(text, |found: &Captures| {
        let said = &found[0];
        // An address or file name keeps its own case.
        let (start, end) = found
            .get(0)
            .map(|m| (m.start(), m.end()))
            .expect("a match has a whole");
        let joined = text[..start].ends_with(['.', '/', '@', '\\', '_'])
            || text[end..].starts_with(['/', '@', '\\', '_'])
            || text[end..]
                .strip_prefix('.')
                .is_some_and(|after| after.starts_with(char::is_alphanumeric));
        if joined {
            return said.to_string();
        }
        TECH_NAMES
            .iter()
            .find(|name| name.eq_ignore_ascii_case(said))
            .map_or_else(|| said.to_string(), |name| name.to_string())
    })
    .into_owned()
}

/// The value of an English number word below one hundred.
fn small(word: &str) -> Option<u64> {
    const UNITS: [&str; 19] = [
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let word = word.to_ascii_lowercase();
    UNITS
        .iter()
        .position(|unit| *unit == word)
        .map(|i| i as u64 + 1)
        .or_else(|| {
            TENS.iter()
                .position(|ten| *ten == word)
                .map(|i| (i as u64 + 2) * 10)
        })
}

fn scale(word: &str) -> Option<u64> {
    match word.to_ascii_lowercase().as_str() {
        "thousand" => Some(1_000),
        "million" => Some(1_000_000),
        "billion" => Some(1_000_000_000),
        _ => None,
    }
}

fn hundred(word: &str) -> bool {
    word.eq_ignore_ascii_case("hundred")
}

/// Reads "twenty five" or "nineteen" from the start of `words`.
fn below_hundred(words: &[&str]) -> Option<(u64, usize)> {
    let first = small(words.first()?)?;
    let unit = words
        .get(1)
        .and_then(|word| small(word))
        .filter(|n| *n < 10);
    match unit {
        Some(unit) if first >= 20 => Some((first + unit, 2)),
        _ => Some((first, 1)),
    }
}

/// The number the whole of `words` says, or `None` if it is not one number:
/// "twenty twenty six" and "one two three" are left as spoken.
fn number_value(words: &[&str]) -> Option<u64> {
    let mut total = 0;
    let mut last_scale = u64::MAX;
    let mut at = 0;
    while at < words.len() {
        let (mut group, used) = below_hundred(&words[at..])?;
        at += used;
        if words.get(at).is_some_and(|word| hundred(word)) {
            group *= 100;
            at += 1;
            if words.get(at).is_some_and(|w| w.eq_ignore_ascii_case("and")) {
                at += 1;
                below_hundred(&words[at..])?;
            }
            if let Some((rest, used)) = below_hundred(&words[at..]) {
                group += rest;
                at += used;
            }
        }
        let Some(size) = words.get(at).and_then(|word| scale(word)) else {
            return (at == words.len()).then_some(total + group);
        };
        if size >= last_scale {
            return None;
        }
        last_scale = size;
        total += group * size;
        at += 1;
        if words.get(at).is_some_and(|w| w.eq_ignore_ascii_case("and")) {
            at += 1;
            below_hundred(&words[at..])?;
        }
    }
    (total > 0).then_some(total)
}

/// 1450 is "1,450", but a year such as 2026 gets no comma.
fn written(value: u64) -> String {
    let digits = value.to_string();
    if value < 1000 || (1900..2100).contains(&value) {
        return digits;
    }
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

static WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"[A-Za-z]+").expect("word pattern is valid"));

const ORDINALS: &[&str] = &[
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "hundredth",
    "thousandth",
];

/// Writes spoken English numbers from ten upwards as digits. Smaller ones,
/// ordinals and anything that is not clearly one number stay as words.
pub fn numbers_as_digits(text: &str) -> String {
    let words: Vec<_> = WORD.find_iter(text).collect();
    let is_number = |word: &str| small(word).is_some() || scale(word).is_some() || hundred(word);
    // Only a space or a hyphen keeps two words in the same number.
    let joined = |i: usize| {
        let gap = &text[words[i - 1].end()..words[i].start()];
        gap == "-" || (!gap.is_empty() && gap.chars().all(|c| c == ' '))
    };
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    while i < words.len() {
        if !is_number(words[i].as_str()) {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < words.len() && joined(end) {
            let word = words[end].as_str();
            let before = words[end - 1].as_str();
            // "two hundred and five", but not "two hundred and three hundred".
            let and = word.eq_ignore_ascii_case("and")
                && (hundred(before) || scale(before).is_some())
                && end + 1 < words.len()
                && joined(end + 1)
                && below_hundred(
                    &words[end + 1..]
                        .iter()
                        .take(2)
                        .map(|w| w.as_str())
                        .collect::<Vec<_>>(),
                )
                .is_some_and(|(_, used)| {
                    words
                        .get(end + 1 + used)
                        .is_none_or(|w| !hundred(w.as_str()) && scale(w.as_str()).is_none())
                });
            if !is_number(word) && !and {
                break;
            }
            end += 1;
        }
        let run: Vec<&str> = words[i..end].iter().map(|w| w.as_str()).collect();
        let ordinal = words.get(end).is_some_and(|next| {
            let next = next.as_str().to_ascii_lowercase();
            joined(end) && (ORDINALS.contains(&next.as_str()) || next.ends_with("ieth"))
        });
        if let Some(value) = number_value(&run).filter(|n| *n >= 10 && !ordinal) {
            out.push_str(&text[copied..words[i].start()]);
            out.push_str(&written(value));
            copied = words[end - 1].end();
        }
        i = end;
    }
    out.push_str(&text[copied..]);
    out
}

/// Every clean-up the user has switched on.
pub fn tidy(text: &str, breaks: bool, corrections: bool, names: bool, digits: bool) -> String {
    let mut text = text.to_string();
    // First, so that a corrected amount is seen as a number.
    if digits {
        text = numbers_as_digits(&text);
    }
    if corrections {
        text = self_corrections(&text);
    }
    if names {
        text = tech_names(&text);
    }
    if breaks {
        text = spoken_breaks(&text);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_on_its_own_becomes_a_break() {
        assert_eq!(
            spoken_breaks("Dear Sam. New line. thank you."),
            "Dear Sam.\nThank you."
        );
        assert_eq!(spoken_breaks("One, new paragraph, two"), "One\n\nTwo");
        assert_eq!(
            spoken_breaks("Bonjour. À la ligne. Merci."),
            "Bonjour.\nMerci."
        );
        assert_eq!(spoken_breaks("first. newline"), "first.\n");
        assert_eq!(spoken_breaks("a. new line. b. new line. c"), "a.\nB.\nC");
    }

    #[test]
    fn the_same_words_inside_a_sentence_stay() {
        for said in [
            "We sell a new line of products.",
            "Add a new paragraph about prices.",
            "Il est passé à la ligne suivante.",
            "",
        ] {
            assert_eq!(spoken_breaks(said), said);
        }
    }

    #[test]
    fn a_new_line_said_last_needs_no_punctuation() {
        assert_eq!(spoken_breaks("High Sam New Line"), "High Sam.\n");
        assert_eq!(
            spoken_breaks("see you soon new paragraph."),
            "see you soon.\n\n"
        );
        for said in ["We launched a new line", "Tell me about your new line."] {
            assert_eq!(spoken_breaks(said), said);
        }
    }

    #[test]
    fn a_corrected_day_month_or_number_keeps_only_the_last() {
        assert_eq!(
            self_corrections("Meet Tuesday, no, Wednesday."),
            "Meet Wednesday."
        );
        assert_eq!(
            self_corrections("On se voit lundi, non, mardi"),
            "On se voit mardi"
        );
        assert_eq!(
            self_corrections("It costs 40, sorry, 50 euros"),
            "It costs 50 euros"
        );
        assert_eq!(self_corrections("Room 3, no, 4, no, 5."), "Room 5.");
        assert_eq!(self_corrections("in June... I mean July"), "in July");
    }

    #[test]
    fn a_no_that_means_no_stays() {
        for said in [
            "Is it Tuesday? No, it is Wednesday.",
            "I have 2, no more.",
            "Call me Monday, not Friday.",
            "Buy 3, no problem.",
            "Tom, no, Sam did it.",
        ] {
            assert_eq!(self_corrections(said), said);
        }
    }

    #[test]
    fn names_get_their_capitals_but_addresses_do_not() {
        assert_eq!(
            tech_names("push it to github and post on linkedin."),
            "push it to GitHub and post on LinkedIn."
        );
        for said in [
            "github.com/me",
            "me@youtube.com",
            "my_json_file",
            "the japan trip",
        ] {
            assert_eq!(tech_names(said), said);
        }
    }

    #[test]
    fn spoken_amounts_become_digits() {
        for (said, written) in [
            (
                "The invoice is one thousand four hundred fifty euros, not one thousand five hundred forty.",
                "The invoice is 1,450 euros, not 1,540.",
            ),
            ("Thirty dollars and thirteen videos", "30 dollars and 13 videos"),
            ("two hundred and five", "205"),
            ("between two hundred and three hundred", "between 200 and 300"),
            ("twenty-five people", "25 people"),
            ("fifteen hundred", "1500"),
            ("two thousand twenty six", "2026"),
            ("two million", "2,000,000"),
        ] {
            let expected = if written == "1500" { "1,500" } else { written };
            assert_eq!(numbers_as_digits(said), expected, "{said}");
        }
    }

    #[test]
    fn words_that_are_not_one_clear_number_stay() {
        for said in [
            "one of the nine",
            "quarter to nine",
            "twenty twenty six",
            "nineteen eighty four",
            "one two three",
            "fifty-fifty",
            "twenty four seven",
            "the twenty first",
            "a hundred times",
            "hundreds of thousands",
        ] {
            assert_eq!(numbers_as_digits(said), said);
        }
    }

    #[test]
    fn a_switch_that_is_off_changes_nothing() {
        let said = "github on Monday, no, Friday. new line. done";
        assert_eq!(tidy(said, false, false, false, false), said);
        assert_eq!(
            tidy(said, true, true, true, true),
            "GitHub on Friday.\nDone"
        );
    }
}
