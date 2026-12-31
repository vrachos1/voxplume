//! Which of the user's languages a text is written in, so the right checker
//! reads it. Writing systems settle most; everyday words settle the rest.

/// Common short words of the languages that share the Latin or Cyrillic script.
const WORDS: &[(&str, &str)] = &[
    (
        "en",
        "the and is are to of you that it for with have this not",
    ),
    (
        "fr",
        "le la les de des et est je vous que pas une pour dans",
    ),
    ("es", "el los las y es que por con para una del se muy pero"),
    ("pt", "o os as e é que não uma para com do da em você"),
    ("it", "il lo gli e è che non una per con di sono della"),
    (
        "de",
        "der die das und ist ich nicht ein eine mit für zu auf",
    ),
    ("nl", "de het een en is ik niet van met voor op dat zijn"),
    ("ca", "els les i és que amb per una dels però molt aquest"),
    ("gl", "o os as e é que non unha para con do da en moi"),
    ("ro", "și este nu că o un pentru cu din la sunt care mai"),
    ("pl", "i w nie na się że z jest do to jak ale czy"),
    ("cs", "a je že se na v to s z ale jak není jsem"),
    ("sk", "a je že sa na v to s z ale ako nie som"),
    ("sl", "in je da se na v to z za ne ali kot sem"),
    ("hr", "i je da se na u to s za ne ali kao sam"),
    ("sv", "och är att det jag inte en på för med som av"),
    ("da", "og er at det jeg ikke en på for med som af"),
    ("nb", "og er at det jeg ikke en på for med som av"),
    ("is", "og er að það ég ekki en á fyrir með sem um"),
    ("tr", "ve bir bu için ile de da ne çok ben değil ama"),
    ("hu", "a az és hogy nem egy is ez de van meg csak"),
    ("lt", "ir yra kad ne su į tai iš bet kaip aš"),
    ("lv", "un ir ka ne ar uz tas no bet kā es"),
    ("ga", "an agus is na tá ní le ar do go sé"),
    ("cy", "y yr a ac yn mae i o ar ei nid"),
    ("eo", "la kaj estas ne de al en mi vi por kun"),
    ("vi", "và là của không có một tôi bạn được cho"),
    ("ru", "и в не на я что он с это как но"),
    ("uk", "і в не на я що він з це як але та"),
    ("bg", "и в не на аз че той с това как но се"),
    ("sr", "и је да се на у то с за не али"),
    ("mk", "и е да се на во тоа со за не но сум"),
    ("mn", "нь байна юм бол энэ гэж би та нэг"),
];

/// Letters that only some languages are written with.
fn script(c: char) -> Option<&'static [&'static str]> {
    Some(match c {
        'a'..='z' | 'A'..='Z' | '\u{C0}'..='\u{24F}' | '\u{1E00}'..='\u{1EFF}' => &[
            "en", "fr", "es", "pt", "it", "de", "nl", "ca", "gl", "ro", "pl", "cs", "sk", "sl",
            "hr", "sv", "da", "nb", "is", "tr", "hu", "lt", "lv", "ga", "cy", "eo", "vi", "sr",
            "ast", "br", "tl",
        ],
        '\u{400}'..='\u{52F}' => &["ru", "uk", "bg", "sr", "mk", "mn", "be"],
        '\u{370}'..='\u{3FF}' => &["el"],
        '\u{530}'..='\u{58F}' => &["hy"],
        '\u{590}'..='\u{5FF}' => &["he"],
        '\u{600}'..='\u{6FF}' => &["ar", "fa"],
        '\u{900}'..='\u{97F}' => &["ne"],
        '\u{B80}'..='\u{BFF}' => &["ta"],
        '\u{10A0}'..='\u{10FF}' => &["ka"],
        '\u{1780}'..='\u{17FF}' => &["km"],
        '\u{3040}'..='\u{30FF}' => &["ja"],
        '\u{4E00}'..='\u{9FFF}' => &["zh", "ja"],
        '\u{AC00}'..='\u{D7AF}' => &["ko"],
        _ => return None,
    })
}

/// The likeliest of `chosen` for this text. `chosen` is sorted by the caller;
/// its first entry that fits the script wins a tie, English before others.
pub fn pick<'a>(text: &str, chosen: &[&'a str]) -> Option<&'a str> {
    let letters = text.chars().find_map(script);
    let mut fitting: Vec<&str> = chosen
        .iter()
        .copied()
        .filter(|code| letters.is_none_or(|these| these.contains(code)))
        .collect();
    fitting.sort_by_key(|code| *code != "en");
    let spoken: Vec<String> = text
        .split(|c: char| !c.is_alphabetic())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    let hits = |code: &str| {
        WORDS
            .iter()
            .find(|(language, _)| *language == code)
            .map_or(0, |(_, common)| {
                spoken
                    .iter()
                    .filter(|word| common.split(' ').any(|c| c == word.as_str()))
                    .count()
            })
    };
    // Nothing fits (a script nobody chose): leave the text alone.
    fitting.into_iter().rev().max_by_key(|code| hits(code))
}

#[cfg(test)]
mod tests {
    use super::pick;

    #[test]
    fn each_text_goes_to_its_language() {
        let mine = ["ar", "de", "en", "fr", "ru"];
        assert_eq!(pick("I will send you the notes", &mine), Some("en"));
        assert_eq!(pick("Je vous envoie les notes demain", &mine), Some("fr"));
        assert_eq!(pick("Ich komme nicht mit der Bahn", &mine), Some("de"));
        assert_eq!(pick("Я не знаю что это", &mine), Some("ru"));
        assert_eq!(pick("سأرسل لك الملاحظات", &mine), Some("ar"));
        assert_eq!(pick("Ok", &mine), Some("en"));
        assert_eq!(pick("안녕하세요", &mine), None);
    }
}
