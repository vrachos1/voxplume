# Architecture

VoxPlume has two halves. The screens are React and TypeScript in `src/`. The core
is Rust in `src-tauri/src/`. They talk through `src/bindings.ts` on one side and
`src-tauri/src/commands/` on the other.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/architecture-dark.png">
  <img src="images/architecture-light.png" alt="How the folders connect">
</picture>

## The four paths

**Dictate.** `shortcut/` hears the keys, `transcription_coordinator.rs` decides
whether to start, stop or cancel, and `actions.rs` runs the dictation. Audio goes
through `managers/` to `engine_supervisor/`, which holds the speech model. The
text is cleaned by `speech_tidy.rs` and put in your text box by `clipboard.rs` or,
with a live model, `live_typing.rs`.

**Correct.** `live_check.rs` reads the box you are typing in. `checking.rs` asks
the installed checkers, including `languagetool.rs` and `checking_model.rs`, and
`live_check.rs` draws the coloured lines.

**Rewrite.** `rewrite.rs` takes the line, sends it with your tone to the text
model, and only replaces it when the answer passes its checks.

**Meetings.** `meetings/record.rs` records the microphone and the call sound on two
tracks. `meetings/` writes them down with the speech model, keeps each meeting in
its own folder and removes old ones.

## Core folders

In `src-tauri/src/`. A name without a slash in the last two columns can also be a
single `.rs` file.

| Folder | What it does | Uses | Used by |
|---|---|---|---|
| [`shortcut/`](../src-tauri/src/shortcut) | Listens for the keys | `secure_input`, `managers`, `settings`, `word_finder`, `utils`, `actions`, `transcription_coordinator`, `word_memory`, `tray`, `overlay`, `autostart`, `clipboard`, `llm_client` | `actions`, `commands`, `secure_input`, `utils` |
| [`managers/`](../src-tauri/src/managers) | Audio, models, transcription and history | `catalog`, `settings`, `audio_toolkit`, `language_detection`, `tray`, `engine_supervisor`, `portable`, `helpers`, `notices`, `utils`, `word_memory`, `live_typing`, `chinese_script`, `overlay`, `actions`, `meetings` | `actions`, `catalog`, `commands`, `language_detection`, `lib`, `meetings`, `shortcut`, `transcription_coordinator`, `tray`, `utils` |
| [`engine_supervisor/`](../src-tauri/src/engine_supervisor) | Runs the speech model in a separate process, so a crash cannot take the app down | `memory`, `audio_toolkit` | `managers` |
| [`audio_toolkit/`](../src-tauri/src/audio_toolkit) | Capture, silence cutting and text handling | - | `actions`, `audio_feedback`, `chinese_script`, `commands`, `engine_supervisor`, `extras`, `language_detection`, `lib`, `managers`, `meetings` |
| [`catalog/`](../src-tauri/src/catalog) | The list of speech models | `managers` | `language_detection`, `languages`, `managers`, `system_languages`, `tray` |
| [`language_detection/`](../src-tauri/src/language_detection) | Works out which language was spoken | `audio_toolkit`, `managers`, `settings`, `catalog` | `commands`, `managers`, `tray` |
| [`commands/`](../src-tauri/src/commands) | What the screens can ask the core to do | `settings`, `portable`, `managers`, `shortcut`, `language_detection`, `audio_feedback`, `audio_toolkit`, `utils`, `apple_intelligence`, `input`, `secure_input`, `notices` | `secure_input` |
| [`meetings/`](../src-tauri/src/meetings) | Records meetings and writes them down | `managers`, `settings`, `portable`, `rewrite`, `audio_toolkit` | `managers` |
| [`paste_tx/`](../src-tauri/src/paste_tx) | A more careful way of pasting (off unless switched on for debugging) | `settings`, `input`, `clipboard` | `clipboard`, `rewrite` |
| [`helpers/`](../src-tauri/src/helpers) | Small hardware checks | `rewrite`, `signal_handle`, `settings`, `word_finder`, `sign`, `word_memory` | `actions`, `managers` |

Updates are in `src-tauri/src/updates.rs`, and the tidying of leftover files in
`src-tauri/src/leftovers.rs`.

## Screen folders

In `src/`.

| Folder | What it does | Uses | Used by |
|---|---|---|---|
| [`overlay/`](../src/overlay) | The recording capsule | `lib`, `i18n`, `components/icons` | - |
| [`components/settings/`](../src/components/settings) | The pages of the app | `components/ui`, `hooks`, `lib`, `stores`, `components/shared`, `components/whats-new`, `components/onboarding`, `i18n`, `utils` | - |
| [`components/onboarding/`](../src/components/onboarding) | The first run | `components/ui`, `lib`, `components/shared`, `hooks`, `stores`, `i18n`, `components/icons` | `components/settings` |
| [`components/shared/`](../src/components/shared) | Pieces used on several pages | `lib`, `components/ui`, `stores` | `components/onboarding`, `components/settings`, `lib` |
| [`components/ui/`](../src/components/ui) | Buttons, switches, inputs | `components/icons`, `lib` | `components/onboarding`, `components/settings`, `components/shared` |
| [`components/icons/`](../src/components/icons) | Icons and the mark | - | `components/notices`, `components/onboarding`, `components/sidebar-status`, `components/ui`, `overlay` |
| [`components/sidebar-status/`](../src/components/sidebar-status) | Progress and warnings | `stores`, `components/icons` | - |
| [`card/`](../src/card) | The suggestion card | `lib` | - |
| [`components/notices/`](../src/components/notices) | Messages to the user | `components/icons`, `lib`, `stores` | - |
| [`components/whats-new/`](../src/components/whats-new) | Release notes window | - | `components/settings` |
| [`stores/`](../src/stores) | What the screens currently know | `i18n` | `components/notices`, `components/onboarding`, `components/settings`, `components/shared`, `components/sidebar-status`, `hooks`, `lib` |
| [`hooks/`](../src/hooks) | Shared React hooks | `lib`, `stores` | `components/onboarding`, `components/settings`, `lib` |
| [`lib/`](../src/lib) | Shared logic | `stores`, `hooks`, `components/shared`, `i18n` | `card`, `components/notices`, `components/onboarding`, `components/settings`, `components/shared`, `components/ui`, `hooks`, `i18n`, `overlay` |
| [`i18n/`](../src/i18n) | Translations | `lib` | `components/onboarding`, `components/settings`, `lib`, `overlay`, `stores` |
| [`utils/`](../src/utils) | Small helpers | - | `components/settings` |
