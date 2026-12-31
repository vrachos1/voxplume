<p align="center">
  <img src="docs/images/hero.svg" width="100%" alt="VoxPlume. Speak it. Write it. Get it right. You dictate a sentence, fix underlined mistakes with a click, and rewrite a blunt message politely.">
</p>

<p align="center">
  <a href="../../releases/latest/download/VoxPlume-setup.exe"><img src="docs/images/button-download.svg" width="300" alt="Download VoxPlume for Windows, free"></a>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/vrachos1/voxplume?color=0B0B0C&label=version"></a>
  <img alt="Windows" src="https://img.shields.io/badge/platform-Windows-0B0B0C">
  <img alt="Runs offline" src="https://img.shields.io/badge/runs-offline-0B0B0C">
  <a href="LICENSE"><img alt="Apache 2.0 licence" src="https://img.shields.io/badge/licence-Apache%202.0-0B0B0C"></a>
</p>

<p align="center">
  <a href="#thirty-seconds-of-it">Watch it work</a> ·
  <a href="#get-it">Install</a> ·
  <a href="#private-by-design">Privacy</a> ·
  <a href="#what-it-cant-do-yet">Limits</a> ·
  <a href="#questions">Questions</a> ·
  <a href="#under-the-hood">For developers</a>
</p>

<br>

## You think faster than you type

So you open one app to dictate. A browser extension checks your grammar. A chat
tab rewrites the email you were too annoyed to write nicely, and something else
takes notes in your meetings. Each one wants its own account. Many want a monthly fee
or send your words to their servers.

VoxPlume is one quiet program that does those four jobs on your own computer.
It's free. There is nothing to sign up for.

| Instead of | You get |
|---|---|
| A dictation app | <kbd>Ctrl</kbd> + <kbd>Space</kbd>, talk, and the words land at your cursor |
| A grammar extension | Coloured lines under mistakes, in the app you're already in |
| An AI chat tab for "make this polite" | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>E</kbd> on the line itself |
| A meeting note-taker | A transcript made on your PC, with no bot joining the call |

<table>
<tr>
<td align="center" width="25%"><h3>80+</h3>speech models to choose from</td>
<td align="center" width="25%"><h3>100+</h3>dictation languages, depending on the model</td>
<td align="center" width="25%"><h3>0</h3>accounts to create</td>
<td align="center" width="25%"><h3>$0</h3>today and next month</td>
</tr>
</table>

## Thirty seconds of it

A short demo of each part.

### 1. Speak it

<p align="center">
  <img src="docs/images/demo-dictate.gif" width="760" alt="Ctrl and Space, a voice drawn as an ink line, then the sentence appears">
</p>

Press <kbd>Ctrl</kbd> + <kbd>Space</kbd> in any text box and talk. A small
capsule draws your voice as an ink line, then the sentence appears.

The "um"s and doubled words get cleaned away. Say "new line" and you get one.
Teach it a colleague's name once, in **My words**, and dictation and spelling
both remember it.

<details>
<summary><b>More things dictation does</b></summary>

- Speech models listed with accuracy, speed and size side by side
- Live text while you talk, on models that support it
- A second shortcut for a second model
- Your signature or clipboard dropped in when you ask by voice
- "Stop dictation", the middle mouse button, and a backup microphone, all optional

</details>

### 2. Write it

<p align="center">
  <img src="docs/images/demo-correct.gif" width="760" alt="A spelling, a grammar and a style mistake are underlined in three colours and fixed with a click">
</p>

**Red** is spelling, **blue** is grammar, **purple** is style and **amber** is
everything else. Click the word to fix it, ignore it or keep it.

It has been tried in Notepad and Edge. Other apps vary, and
[telling us where it fails](../../issues/new/choose) really helps.

### 3. Get it right

<p align="center">
  <img src="docs/images/demo-rewrite.gif" width="760" alt="A casual line is rewritten as a polite one">
</p>

Put your cursor in a line, press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> +
<kbd>E</kbd> and pick a tone: fix only, professional, friendly, shorter, bullet
points, plain English, or one you describe yourself. Your mail app can default to
formal while your chat app stays relaxed.

### And keep your meetings

<p align="center">
  <img src="docs/images/demo-meetings.gif" width="760" alt="A meeting is recorded and written down as two speakers, you and the others">
</p>

Press **Record now**. Your microphone and the call sound are recorded and written
down as *You* and *Others*. Recordings you don't star go to the Recycle Bin after
7 days, and you can change that. Please tell people before you record them.

Meetings is the newest part and has had the least testing.

## A look inside

| | |
|:-:|:-:|
| <img src="docs/images/home.png" alt="The home page"><br><sub>**Home**: everything at a glance</sub> | <img src="docs/images/dark.png" alt="The dark theme"><br><sub>**Dark theme**</sub> |
| <img src="docs/images/dictate.png" alt="The Dictate page"><br><sub>**Dictate**: model, shortcuts and clean-up</sub> | <img src="docs/images/models.png" alt="The speech models list"><br><sub>**Speech models**: pick what suits your computer</sub> |
| <img src="docs/images/correct.png" alt="The Correct page"><br><sub>**Correct**: languages and checkers</sub> | <img src="docs/images/rewrite.png" alt="The Rewrite page"><br><sub>**Rewrite**: your tones</sub> |
| <img src="docs/images/transcript.png" alt="A meeting transcript"><br><sub>**Meetings**: a transcript you can search</sub> | <img src="docs/images/words.png" alt="The My words page"><br><sub>**My words**: names and terms</sub> |

## Get it

1. **Download** [`VoxPlume-setup.exe`](../../releases/latest/download/VoxPlume-setup.exe).
2. **Run it.** The installer isn't signed yet, so Windows may show a blue warning.
   Choose **More info**, then **Run anyway**.
3. **Follow the setup.** Pick your languages and a speech model, then try a
   dictation before you finish.

Models are separate downloads, so you only take what you use.

| Checking pack | What it adds | What it costs you |
|---|---|---|
| Built-in grammar (English) | Works straight away | Very little |
| Spelling dictionaries | More languages | Under 2 MB each |
| LanguageTool | Better grammar | 300 MB download, about 0.5 GB of memory while running |
| Writing model | Harder sentences, rewriting, meeting summaries | 0.5 GB to 5.7 GB download |

## Shortcuts

<p align="center">
  <img src="docs/images/shortcuts.svg" width="100%" alt="Ctrl Space dictates. Ctrl Shift E rewrites. Ctrl Shift period fixes the word at the cursor. Ctrl Alt V types the last dictation again.">
</p>

<kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>A</kbd> dictates with your second model.
You can change all of them.

## Private by design

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/flow-dark.png">
  <img src="docs/images/flow-light.png" alt="How dictation, correction, rewriting and meetings work, all on your computer">
</picture>

- Your voice, text and meetings are processed on your computer. The one
  exception is if you choose to connect an online text model with your own key.
- There is no account, advertising or usage tracking.
- To underline mistakes, it reads the text box you're writing in through Windows
  accessibility. It skips password boxes and terminals, and you can switch it off.
- The GitHub version asks GitHub for new releases. You can switch that off too.
- You don't have to take our word for it. [The code is right here](src-tauri/src),
  and the [privacy policy](PRIVACY.md) is short.

## What it can't do yet

Better you hear it now than after installing.

- **Windows only.**
- **Young software.** It has been tested on one Windows 11 computer. Expect rough
  edges on yours.
- **Checkers miss things.** A writing model is sometimes confidently wrong, so
  read a suggestion before you accept it.
- **Writing models are hungry.** They need a few GB of free memory while working.
- **Some newer screens are still in English,** even with the menus translated.

## Questions

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

Yes. There is no paid tier. It runs on your computer, so there is no server bill
to pass on to you.
</details>

<details>
<summary><b>Does it work without the internet?</b></summary>

Yes, once your model and packs are downloaded.
</details>

<details>
<summary><b>What computer do I need?</b></summary>

Dictation alone is light, and the model list shows the size of each model before
you download it. Rewriting with a writing model needs more memory.
</details>

<details>
<summary><b>Why does Windows warn me about the installer?</b></summary>

Windows warns about new apps without a paid publisher certificate. You can read
every line of the code here, or [build it yourself](BUILD.md).
</details>

<details>
<summary><b>How do updates work?</b></summary>

VoxPlume tells you when a new version is out, and **About** installs it. You can
let it install by itself or switch the check off. Updates are signed, and the app
refuses one that isn't.
</details>

<details>
<summary><b>Where are my settings and recordings?</b></summary>

In `%APPDATA%\app.voxplume.desktop`.
</details>

## Under the hood

Rust underneath, React and TypeScript for the screens, held together by
[Tauri](https://tauri.app).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/architecture-dark.png">
  <img src="docs/images/architecture-light.png" alt="Screens, the bridge to the core, and the dictate, correct, rewrite and meetings code">
</picture>

```powershell
bun install
bun run tauri dev
```

[BUILD.md](BUILD.md) lists what to install first.

<details>
<summary><b>Where to look if you want to change something</b></summary>

| Part | Start here |
|---|---|
| Recording and shortcuts | `src-tauri/src/shortcut/`, `actions.rs` |
| Which speech models are offered | `src-tauri/src/catalog/` |
| What happens to words after they're heard | `src-tauri/src/speech_tidy.rs` |
| The coloured lines | `src-tauri/src/live_check.rs`, `checking.rs` |
| Tones and rewriting | `src-tauri/src/rewrite.rs` |
| Meetings | `src-tauri/src/meetings/` |
| A page of the app | `src/components/settings/` |
| The recording capsule | `src/overlay/` |
| A translation | `src/i18n/locales/` |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) goes through it folder by folder.

</details>

## Help make it better

- **It failed in some app?** [Open a bug report](../../issues/new/choose). This is
  the most useful thing you can do.
- **You speak one of the translated languages?** Fix what sounds odd in
  [`src/i18n/locales`](src/i18n/locales).
- **You write code?** Start with [CONTRIBUTING.md](CONTRIBUTING.md).
- **You just like it?** A star helps the next person find it.

## Credits and licence

VoxPlume is [Apache 2.0](LICENSE). Credits for the code it is built from are in
[NOTICE](NOTICE).

Downloads keep their own licences: each speech and writing model (see its page),
[LanguageTool](https://languagetool.org) (LGPL),
[Eclipse Temurin](https://adoptium.net) (GPL with Classpath Exception),
[llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT) and the spelling
dictionaries. [Harper](https://github.com/Automattic/harper) (Apache 2.0) is
built in. The fonts are listed in `src/assets/fonts/LICENSE-fonts.txt`.

<p align="center"><br><b>Speak it. Write it. Get it right.</b><br><br>
<a href="../../releases/latest/download/VoxPlume-setup.exe">Download for Windows</a></p>
