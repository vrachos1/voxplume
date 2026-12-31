//! Types the dictation into the focused app while the user is still speaking.
//!
//! Safety rule: VoxPlume only ever deletes characters it typed itself, and
//! only while the cursor is surely still behind them. When the user clicks or
//! types, what is already there is left alone and typing carries on at the new
//! cursor. After a click elsewhere than on text it waits, because keys sent to
//! a list or a web page would act as shortcuts.

use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use tauri::AppHandle;

/// What the user did since we last looked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    /// Typed or edited with the keyboard, without moving to another field.
    Key,
    /// Clicked into a text field; holds the control that took the focus.
    ClickOnText(isize),
    /// Clicked anywhere else, or pressed a key that moves the focus.
    ClickElsewhere,
    /// Enter, which may send a message and stay, or leave the text field.
    Enter,
}

/// What live typing needs from the computer. Faked in tests.
pub trait Desk {
    /// The window and control that would receive keys now.
    fn target(&self) -> Option<isize>;
    /// Ctrl, Alt or the Windows key is down, so keys would act as shortcuts.
    fn modifiers_held(&self) -> bool;
    /// A key was pressed a moment ago.
    fn typing_now(&self) -> bool;
    /// The focus is surely on something that accepts text.
    fn in_text_field(&self) -> bool;
    /// The user's latest click or key press, reported once.
    fn take_touch(&mut self) -> Option<Touch>;
    /// Deletes `backspaces` characters, then types `text`. A line break in it
    /// must be added without pressing Enter.
    fn send(&mut self, backspaces: usize, text: &str) -> Result<(), String>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Finish {
    /// Nothing was typed live: paste as usual.
    NothingTyped,
    /// The text in the app now equals the final text.
    Done,
    /// The text is complete, but the cursor is elsewhere: do not press Enter.
    DoneButMoved,
    /// Words were typed but cannot safely be changed any more.
    LeftAsTyped,
}

/// Holds a new wording back until two updates in a row agree on it, so words
/// are not typed, deleted and typed again while the model is still unsure.
#[derive(Default)]
pub struct Steady {
    previous: String,
    shown: String,
}

impl Steady {
    pub fn settle(&mut self, next: &str) -> &str {
        let agreed = agreed_words(&self.previous, next);
        if !self.shown.starts_with(agreed) {
            self.shown = agreed.to_string();
        }
        self.previous = next.to_string();
        &self.shown
    }

    /// Nothing newer has arrived for a moment, so the latest wording stands.
    pub fn quiet(&mut self) -> &str {
        self.shown.clone_from(&self.previous);
        &self.shown
    }
}

/// The start both texts share, without a half-finished word at its end.
fn agreed_words<'a>(a: &str, b: &'a str) -> &'a str {
    let mut end = 0;
    let mut ours = a.chars();
    for c in b.chars() {
        if ours.next() != Some(c) {
            break;
        }
        end += c.len_utf8();
    }
    let in_word = |text: &str| text[end..].starts_with(char::is_alphanumeric);
    if in_word(a) || in_word(b) {
        end = b[..end].rfind(char::is_whitespace).map_or(0, |space| space);
    }
    &b[..end]
}

/// One dictation's live typing.
pub struct Session {
    /// The control we type into.
    target: isize,
    /// What we typed there and may still correct.
    typed: String,
    /// Characters of the dictation left behind at earlier cursors.
    frozen: usize,
    waiting: bool,
    /// The user clicked or typed, so Enter must not be pressed for them.
    interrupted: bool,
    /// Enter was pressed; look where it left us once the keys are quiet.
    check_field: bool,
}

/// How to turn `typed` into `wanted`: characters to delete, then text to add.
pub fn edit<'a>(typed: &str, wanted: &'a str) -> (usize, &'a str) {
    let mut kept = 0;
    let mut remaining = typed.chars();
    for c in wanted.chars() {
        if remaining.clone().next() != Some(c) {
            break;
        }
        remaining.next();
        kept += c.len_utf8();
    }
    (remaining.count(), &wanted[kept..])
}

/// Enter submits in chat apps, so a line break is typed as a space.
pub(crate) fn one_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

impl Session {
    pub fn new(target: isize) -> Self {
        Self {
            target,
            typed: String::new(),
            frozen: 0,
            waiting: false,
            interrupted: false,
            check_field: false,
        }
    }

    /// Brings the typed text up to `wanted`, or does nothing if unsafe.
    pub fn update(&mut self, wanted: &str, desk: &mut dyn Desk) {
        if self.follow(desk) && !desk.modifiers_held() {
            let rest: String = one_line(wanted).chars().skip(self.frozen).collect();
            self.send(&rest, desk);
        }
    }

    /// Brings the typed text to its final form.
    pub fn finish(&mut self, wanted: &str, desk: &mut dyn Desk) -> Finish {
        if self.frozen == 0 && self.typed.is_empty() {
            return Finish::NothingTyped;
        }
        // Twice: the first look may only notice a fresh click.
        let here = (self.follow(desk) || self.follow(desk)) && !desk.modifiers_held();
        // Only now are line breaks added: while speaking they are spaces.
        let lines = wanted.replace("\r\n", "\n").replace('\r', "\n");
        let rest: String = lines.chars().skip(self.frozen).collect();
        if here {
            self.send(&rest, desk);
        }
        match (self.typed == rest, here) {
            (true, true) if !self.interrupted => Finish::Done,
            (true, _) => Finish::DoneButMoved,
            (false, _) => Finish::LeftAsTyped,
        }
    }

    /// Whether keys sent now would land where we mean them to.
    fn follow(&mut self, desk: &mut dyn Desk) -> bool {
        if let Some(touch) = desk.take_touch() {
            self.interrupted = true;
            self.frozen += self.typed.chars().count();
            self.typed.clear();
            // Only a click into a text field moves us or ends a wait.
            match touch {
                Touch::ClickOnText(control) => {
                    self.target = control;
                    self.waiting = false;
                }
                Touch::ClickElsewhere => self.waiting = true,
                Touch::Key => {}
                Touch::Enter => self.check_field = true,
            }
            return false;
        }
        // Never mix our words into theirs.
        if desk.typing_now() {
            return false;
        }
        if std::mem::take(&mut self.check_field) && !desk.in_text_field() {
            self.waiting = true;
        }
        !self.waiting && desk.target() == Some(self.target)
    }

    fn send(&mut self, wanted: &str, desk: &mut dyn Desk) {
        let (backspaces, added) = edit(&self.typed, wanted);
        if backspaces == 0 && added.is_empty() {
            return;
        }
        match desk.send(backspaces, added) {
            Ok(()) => self.typed = wanted.to_string(),
            Err(e) => {
                log::warn!("Live typing paused: {e}");
                self.waiting = true;
            }
        }
    }
}

// One thread owns the session, so the main thread never waits on a lock while
// that thread is waiting for the main thread to type.
enum Command {
    Begin(AppHandle),
    Update(String),
    Finish(String, mpsc::Sender<Finish>),
    Discard,
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static SENDER: Lazy<mpsc::Sender<Command>> = Lazy::new(|| {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || run(receiver));
    sender
});

/// Starts live typing into whatever has the cursor now.
pub fn begin(app: &AppHandle) {
    ACTIVE.store(true, Ordering::SeqCst);
    let _ = SENDER.send(Command::Begin(app.clone()));
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn update(wanted: String) {
    if is_active() {
        let _ = SENDER.send(Command::Update(wanted));
    }
}

/// Ends the dictation. Call off the main thread: it waits for the typing.
pub fn finish(wanted: &str) -> Finish {
    if !ACTIVE.swap(false, Ordering::SeqCst) {
        return Finish::NothingTyped;
    }
    let (reply, answer) = mpsc::channel();
    let _ = SENDER.send(Command::Finish(wanted.to_string(), reply));
    answer.recv().unwrap_or(Finish::NothingTyped)
}

/// A terminal is in front, where a line break runs the command.
pub fn in_terminal() -> bool {
    desk::in_terminal()
}

/// Forgets the dictation and leaves what was typed. Never blocks.
pub fn discard() {
    if ACTIVE.swap(false, Ordering::SeqCst) {
        let _ = SENDER.send(Command::Discard);
    }
}

/// How long without a newer wording before the latest one is typed.
const SETTLE: Duration = Duration::from_millis(800);

fn run(receiver: mpsc::Receiver<Command>) {
    let mut current: Option<(Session, desk::Real)> = None;
    let mut steady = Steady::default();
    loop {
        let command = match receiver.recv_timeout(SETTLE) {
            Ok(command) => command,
            // The speaker paused: type the words still being held back.
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some((session, desk)) = current.as_mut() {
                    session.update(steady.quiet(), desk);
                }
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        match command {
            Command::Begin(app) => {
                steady = Steady::default();
                current = desk::Real::new(app)
                    .and_then(|desk| Some((Session::new(desk.target()?), desk)));
            }
            Command::Update(wanted) => {
                if let Some((session, desk)) = current.as_mut() {
                    session.update(steady.settle(&wanted), desk);
                }
            }
            Command::Finish(wanted, reply) => {
                let outcome = current
                    .take()
                    .map_or(Finish::NothingTyped, |(mut s, mut d)| {
                        d.wait_for_quiet();
                        s.finish(&wanted, &mut d)
                    });
                let _ = reply.send(outcome);
            }
            Command::Discard => current = None,
        }
    }
}

#[cfg(target_os = "windows")]
#[path = "live_typing_windows.rs"]
mod desk;

/// Live typing is built for Windows only so far.
#[cfg(not(target_os = "windows"))]
mod desk {
    pub fn in_terminal() -> bool {
        false
    }

    pub struct Real;
    impl Real {
        pub fn new(_app: tauri::AppHandle) -> Option<Self> {
            None
        }
        pub fn wait_for_quiet(&self) {}
    }
    impl super::Desk for Real {
        fn target(&self) -> Option<isize> {
            None
        }
        fn modifiers_held(&self) -> bool {
            false
        }
        fn typing_now(&self) -> bool {
            false
        }
        fn in_text_field(&self) -> bool {
            false
        }
        fn take_touch(&mut self) -> Option<super::Touch> {
            None
        }
        fn send(&mut self, _backspaces: usize, _text: &str) -> Result<(), String> {
            Err("not supported".into())
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_word_is_typed_once_two_updates_agree() {
        let mut steady = super::Steady::default();
        assert_eq!(steady.settle("This is a lif"), "");
        assert_eq!(steady.settle("This is a life"), "This is a");
        assert_eq!(steady.settle("This is a live test"), "This is a");
        assert_eq!(
            steady.settle("This is a live test now"),
            "This is a live test"
        );
        assert_eq!(steady.quiet(), "This is a live test now");
    }

    #[test]
    fn a_change_of_mind_is_deleted_only_when_repeated() {
        let mut steady = super::Steady::default();
        steady.settle("put it in there box");
        assert_eq!(steady.quiet(), "put it in there box");
        assert_eq!(steady.settle("put it in their box"), "put it in there box");
        assert_eq!(steady.settle("put it in their box"), "put it in their box");
    }

    #[test]
    fn settling_never_cuts_a_letter_in_half() {
        let mut steady = super::Steady::default();
        steady.settle("été à Zürich");
        assert_eq!(steady.settle("été à Zoo"), "été à");
    }

    use super::*;

    /// A text box holding what the user had, plus whatever is sent to it.
    struct Fake {
        text: String,
        target: isize,
        modifiers: bool,
        touch: Option<Touch>,
        typing: bool,
        in_field: bool,
    }

    impl Fake {
        fn holding(text: &str) -> Self {
            Self {
                text: text.into(),
                target: 1,
                modifiers: false,
                touch: None,
                typing: false,
                in_field: true,
            }
        }
    }

    impl Desk for Fake {
        fn target(&self) -> Option<isize> {
            Some(self.target)
        }
        fn modifiers_held(&self) -> bool {
            self.modifiers
        }
        fn typing_now(&self) -> bool {
            self.typing
        }
        fn in_text_field(&self) -> bool {
            self.in_field
        }
        fn take_touch(&mut self) -> Option<Touch> {
            self.touch.take()
        }
        fn send(&mut self, backspaces: usize, text: &str) -> Result<(), String> {
            for _ in 0..backspaces {
                self.text.pop();
            }
            self.text.push_str(text);
            Ok(())
        }
    }

    #[test]
    fn edit_counts_characters_not_bytes() {
        assert_eq!(edit("", "Hello"), (0, "Hello"));
        assert_eq!(edit("Hello", "Hello there"), (0, " there"));
        assert_eq!(edit("open nova ", "open NovaKit"), (5, "NovaKit"));
        assert_eq!(edit("été là", "été ici"), (2, "ici"));
    }

    #[test]
    fn words_appear_as_they_settle_and_are_corrected_in_place() {
        let mut desk = Fake::holding("Note: ");
        let mut session = Session::new(1);
        session.update("open nova", &mut desk);
        assert_eq!(desk.text, "Note: open nova");
        session.update("open NovaKit", &mut desk);
        assert_eq!(session.finish("open NovaKit.", &mut desk), Finish::Done);
        assert_eq!(desk.text, "Note: open NovaKit.");
    }

    #[test]
    fn after_switching_window_nothing_is_typed_until_text_is_clicked() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("first", &mut desk);
        desk.target = 2;
        session.update("first second", &mut desk);
        assert_eq!(desk.text, "first");
        assert_eq!(
            session.finish("first second", &mut desk),
            Finish::LeftAsTyped
        );
        assert_eq!(desk.text, "first");
    }

    #[test]
    fn coming_back_to_the_same_field_carries_on() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("first", &mut desk);
        desk.target = 2;
        session.update("first second", &mut desk);
        desk.target = 1;
        session.update("first second third", &mut desk);
        assert_eq!(desk.text, "first second third");
    }

    #[test]
    fn typing_follows_a_click_into_another_text_field() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("first", &mut desk);
        desk.touch = Some(Touch::ClickOnText(2));
        desk.target = 2;
        desk.text = "other: ".into();
        session.update("first second", &mut desk);
        session.update("first second", &mut desk);
        assert_eq!(desk.text, "other:  second");
        assert_eq!(
            session.finish("first second.", &mut desk),
            Finish::DoneButMoved
        );
        assert_eq!(desk.text, "other:  second.");
    }

    #[test]
    fn a_click_that_is_not_on_text_makes_it_wait() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        desk.touch = Some(Touch::ClickElsewhere);
        session.update("hello", &mut desk);
        session.update("hello there", &mut desk);
        assert_eq!(desk.text, "");
        desk.touch = Some(Touch::ClickOnText(1));
        session.update("hello there you", &mut desk);
        session.update("hello there you", &mut desk);
        assert_eq!(desk.text, "hello there you");
    }

    #[test]
    fn text_before_the_users_own_typing_is_never_deleted() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("helo", &mut desk);
        desk.touch = Some(Touch::Key);
        desk.text.push_str(" mine");
        session.finish("hello", &mut desk);
        assert!(desk.text.starts_with("helo mine"), "{}", desk.text);
    }

    #[test]
    fn enter_is_not_sent_after_a_click_elsewhere_once_all_is_typed() {
        for touch in [Touch::ClickOnText(1), Touch::ClickElsewhere, Touch::Key] {
            let mut desk = Fake::holding("");
            let mut session = Session::new(1);
            session.update("hello", &mut desk);
            desk.touch = Some(touch);
            assert_ne!(
                session.finish("hello", &mut desk),
                Finish::Done,
                "{touch:?}"
            );
        }
    }

    #[test]
    fn a_key_press_does_not_end_a_wait() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        desk.touch = Some(Touch::ClickElsewhere);
        session.update("hello", &mut desk);
        desk.touch = Some(Touch::Key);
        session.update("hello there", &mut desk);
        session.update("hello there", &mut desk);
        assert_eq!(desk.text, "");
    }

    #[test]
    fn focus_moving_on_after_a_click_is_not_followed() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        desk.touch = Some(Touch::ClickOnText(2));
        session.update("hello", &mut desk);
        desk.target = 3;
        session.update("hello", &mut desk);
        assert_eq!(desk.text, "");
    }

    #[test]
    fn words_are_held_while_the_user_is_typing() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("one", &mut desk);
        desk.typing = true;
        session.update("one two", &mut desk);
        assert_eq!(desk.text, "one");
        desk.typing = false;
        session.update("one two", &mut desk);
        assert_eq!(desk.text, "one two");
    }

    #[test]
    fn enter_carries_on_in_the_same_text_field_only() {
        for (in_field, expected) in [(true, "one two"), (false, "one")] {
            let mut desk = Fake::holding("");
            let mut session = Session::new(1);
            session.update("one", &mut desk);
            desk.touch = Some(Touch::Enter);
            desk.in_field = in_field;
            session.update("one two", &mut desk);
            session.update("one two", &mut desk);
            assert_eq!(desk.text, expected);
        }
    }

    #[test]
    fn nothing_is_sent_while_a_shortcut_key_is_held() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        desk.modifiers = true;
        session.update("hello", &mut desk);
        assert_eq!(desk.text, "");
        desk.modifiers = false;
        session.update("hello you", &mut desk);
        assert_eq!(desk.text, "hello you");
    }

    #[test]
    fn complete_text_in_a_window_left_behind_is_not_submitted() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("hello", &mut desk);
        desk.target = 2;
        assert_eq!(session.finish("hello", &mut desk), Finish::DoneButMoved);
    }

    #[test]
    fn with_nothing_typed_the_normal_paste_is_used() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        assert_eq!(session.finish("hello", &mut desk), Finish::NothingTyped);
        assert_eq!(desk.text, "");
    }

    #[test]
    fn line_breaks_are_spaces_while_speaking() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("one\ntwo\r\nthree", &mut desk);
        assert_eq!(desk.text, "one two three");
    }

    #[test]
    fn line_breaks_arrive_when_the_dictation_ends() {
        let mut desk = Fake::holding("");
        let mut session = Session::new(1);
        session.update("one\ntwo", &mut desk);
        assert_eq!(
            session.finish("one\r\ntwo\n\nthree", &mut desk),
            Finish::Done
        );
        assert_eq!(desk.text, "one\ntwo\n\nthree");
    }
}
