<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/banner-dark.png">
    <img src="docs/images/banner-light.png" alt="VoxPlume. Speak it. Write it. Get it right." width="100%">
  </picture>
</p>

<p align="center">
  <a href="../../releases/latest/download/VoxPlume-setup.exe"><img alt="Download for Windows" src="https://img.shields.io/badge/Download%20for%20Windows-0B0B0C?style=for-the-badge"></a>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/vrachos1/voxplume?color=0B0B0C&label=version"></a>
  <img alt="Windows" src="https://img.shields.io/badge/platform-Windows-0B0B0C">
  <img alt="Runs offline" src="https://img.shields.io/badge/runs-offline-0B0B0C">
  <img alt="Apache 2.0 licence" src="https://img.shields.io/badge/licence-Apache%202.0-0B0B0C">
  <img alt="Free" src="https://img.shields.io/badge/price-free-0B0B0C">
</p>

<p align="center">
  <a href="#what-it-does">What it does</a> ·
  <a href="#a-look-inside">Screenshots</a> ·
  <a href="#updates">Updates</a> ·
  <a href="#private-by-design">Privacy</a> ·
  <a href="#under-the-hood">Under the hood</a> ·
  <a href="BUILD.md">Build it</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <img src="docs/images/home.png" width="900" alt="The VoxPlume home page: Dictate, Correct and Rewrite, with the last dictation">
</p>

**VoxPlume is a free writing assistant for Windows that works on your own
computer.** Talk instead of typing, see your mistakes underlined in any app,
change the tone of a line with two keys, and get a written record of your
meetings. No account, no subscription, and your voice stays with you.

## What it does

### Dictate anywhere

<p align="center">
  <img src="docs/images/demo-dictate.gif" width="720" alt="Ctrl and Space, a voice drawn as an ink line, then the sentence appears">
</p>

Press <kbd>Ctrl</kbd> + <kbd>Space</kbd> in any text box and talk. A small
capsule draws your voice as an ink line, then the words appear at your cursor.

- Choose your speech model, with its accuracy, speed and size side by side
- Cleans up "um", repeated words and spoken commands such as "new line"
- Live dictation on models that support it
- Your signature or clipboard filled in when you ask for it by voice
- Optional: say "stop dictation", use the middle mouse button, set a backup microphone

### Correct as you write

<p align="center">
  <img src="docs/images/demo-correct.gif" width="720" alt="A spelling, a grammar and a style mistake are underlined in three colours and fixed with a click">
</p>

Coloured lines appear under mistakes in the app you are writing in: **red** for
spelling, **blue** for grammar, **purple** for style, **amber** for the rest.
Click a word to fix it, ignore it or add it to your words.

It has been tried in Notepad and Edge. Other apps vary.

### Rewrite in your tone

<p align="center">
  <img src="docs/images/demo-rewrite.gif" width="720" alt="A casual line is rewritten as a polite one">
</p>

Put your cursor in a line, press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> +
<kbd>E</kbd> and pick a tone: fix only, professional, friendly, shorter, bullet points, plain
English, or a tone you write yourself. You can give a program its own tone.

### Keep your meetings

<p align="center">
  <img src="docs/images/demo-meetings.gif" width="720" alt="A meeting is recorded and written down as two speakers, you and the others">
</p>

Press **Record now**. Your microphone and the call sound are recorded, then
written down on your computer as *You* and *Others*, ready to search.
Recordings you do not star go to the Recycle Bin after 7 days, and you can
change that. Tell people before you record them.

Meetings is new and has had little testing so far.

## A look inside

| | |
|:-:|:-:|
| <img src="docs/images/dictate.png" alt="The Dictate page"><br><sub>**Dictate**: model, shortcuts and clean-up</sub> | <img src="docs/images/models.png" alt="The speech models list"><br><sub>**Speech models**: pick what suits your computer</sub> |
| <img src="docs/images/correct.png" alt="The Correct page"><br><sub>**Correct**: languages and checkers</sub> | <img src="docs/images/rewrite.png" alt="The Rewrite page"><br><sub>**Rewrite**: tones for the shortcut</sub> |
| <img src="docs/images/transcript.png" alt="A meeting transcript"><br><sub>**Meetings**: a transcript you can search</sub> | <img src="docs/images/words.png" alt="The My words page"><br><sub>**My words**: names and terms, shared by everything</sub> |
| <img src="docs/images/history.png" alt="The History page"><br><sub>**History**: find, copy and star old dictations</sub> | <img src="docs/images/dark.png" alt="The dark theme"><br><sub>**Dark theme**</sub> |

## Get it

1. Download [`VoxPlume-setup.exe`](../../releases/latest/download/VoxPlume-setup.exe).
2. Run it. The installer is not signed yet, so Windows may show a warning:
   choose **More info**, then **Run anyway**.
3. Follow the setup: it shows what VoxPlume does, asks for your languages and a
   speech model, and lets you try a dictation.

Speech models and checking packs are separate downloads, so you only take what
you use.

| Checking pack | What it adds | What it costs |
|---|---|---|
| Built-in grammar (English) | Works straight away | Very little |
| Spelling dictionaries | More languages | Under 2 MB each |
| LanguageTool | Better grammar | 300 MB download, about 0.5 GB of memory while in use |
| Writing model | Harder sentences, rewriting and meeting summaries | From 0.5 GB to 5.7 GB to download |

No checker catches everything, and a writing model is sometimes wrong. Read a
suggestion before you accept it.

## Updates

VoxPlume tells you when a new version is out, and **About** installs it for you.
You can let it install by itself, or switch the check off. Updates are signed,
and the app refuses one that is not.

## Shortcuts

| Keys | What happens |
|---|---|
| <kbd>Ctrl</kbd> + <kbd>Space</kbd> | Dictate |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>A</kbd> | Dictate with your second model |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>V</kbd> | Type the last dictation again |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>E</kbd> | Rewrite the selection or line |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>.</kbd> | Suggestions for the word at the cursor |

You can change all of them in Settings.

## Private by design

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/flow-dark.png">
  <img src="docs/images/flow-light.png" alt="How dictation, correction, rewriting and meetings work, all on your computer">
</picture>

- Your voice, your text and your meetings are processed on your computer.
- To tell you about new versions, it asks GitHub now and then. You can switch
  that off.
- To underline mistakes, VoxPlume reads the text box you are writing in, through
  Windows accessibility. It skips password boxes and terminals, does not log what
  it reads, and you can switch it off.
- Using names on screen and learning from your fixes are off until you turn them on.

## Under the hood

Built with [Tauri](https://tauri.app): Rust underneath, React and TypeScript for
the screens.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/architecture-dark.png">
  <img src="docs/images/architecture-light.png" alt="Screens, the bridge to the core, and the dictate, correct, rewrite and meetings code">
</picture>

| If you want to change | Start here |
|---|---|
| Recording and shortcuts | `src-tauri/src/shortcut/`, `actions.rs` |
| Which speech models are offered | `src-tauri/src/catalog/` |
| What happens to the words after they are heard | `src-tauri/src/speech_tidy.rs` |
| The coloured lines | `src-tauri/src/live_check.rs`, `checking.rs` |
| Tones and rewriting | `src-tauri/src/rewrite.rs` |
| Meetings | `src-tauri/src/meetings/` |
| A page of the app | `src/components/settings/` |
| The recording capsule | `src/overlay/` |
| A translation | `src/i18n/locales/` |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) goes through it folder by folder.

### Build it yourself

[BUILD.md](BUILD.md) lists what to install. Then:

```powershell
bun install
bun run tauri dev
```

## Questions

**Does it work without the internet?** Yes, once your model and packs are
downloaded.

**What computer do I need?** It has been tested on one Windows 11 computer, so
expect rough edges on yours. Dictation alone is light; a writing model needs a
few GB of free memory while it works.

**Which languages?** Dictation depends on the speech model you pick, and the
model list shows what each one understands. The menus are translated, though
some newer pages are still in English.

**Where are my settings and recordings?** In `%APPDATA%\app.voxplume.desktop`.

## Contributing

Bug reports are the most useful thing right now, especially "it did not work in
this app". See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[Apache 2.0](LICENSE). VoxPlume is built from MIT-licensed code, which stays
under the MIT licence: see [LICENSE-MIT](LICENSE-MIT) and [NOTICE](NOTICE).

Downloads keep their own licences: each speech and writing model (see its page),
[LanguageTool](https://languagetool.org) (LGPL),
[Eclipse Temurin](https://adoptium.net) (GPL with Classpath Exception),
[llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT) and the spelling
dictionaries. [Harper](https://github.com/Automattic/harper) (Apache 2.0) is
built in. The fonts are listed in `src/assets/fonts/LICENSE-fonts.txt`.
