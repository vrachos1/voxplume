# Contributing

Thank you for taking the time.

## Reporting a bug

Open an issue and say:

- what you did, step by step
- what you expected and what happened instead
- which app you were typing in
- your Windows version and speech model

Remove anything private from logs and screenshots before you attach them.

## Changing the code

Open an issue first for anything bigger than a small fix, so we agree on it
before you spend the time.

Keep a pull request to one thing. Before you send it, run:

```powershell
bun run lint
bun x prettier --check src
bun run check:translations
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
```

Every piece of text the app shows lives in `src/i18n/locales/en/translation.json`
and needs an entry in the other languages too.

## Translations

Fixes from people who speak the language are very welcome. Edit the file for your
language in `src/i18n/locales/`.
