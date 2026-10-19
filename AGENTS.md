# rt-translate

Draft. The owner will edit this file. After an edit, the edited text wins over this draft.

## Product

Working name: `rt-translate`.

This is a desk tool for talking with customers. The owner chooses two languages in the window: my language, and the customer language. My language defaults to Vietnamese. Neither language is fixed in code.

Input is the clipboard, plus a box where the owner can type a reply in their language. Do not add a file drop or a selection grabber unless the owner asks.

Ctrl+Alt+C is the reply shortcut. It reads the clipboard, treats that text as my language, skips Jev, asks DeepSeek for the customer language, and writes the reply back onto the clipboard. The shortcut exists only while the app is open. It is not an install and it is not an autostart entry. Do not add another hotkey unless the owner asks.

On each text, in order:

1. Jev API decides. Jev is TypeSafe's decision model. It returns a typed decision. It does not write the translation. It chooses `translate` or `skip`, and it names the language (`vi`, `en`, `zh`, `ja`, `ko`, or `other`).
2. DeepSeek API translates, only if Jev chose `translate` or the owner clicks Translate anyway.

Direction, in auto mode:

- Text in my language is translated into the customer language. Both names are text fields. The owner can paste a language name into either one. The result is the reply they paste to the customer.
- Any other language is translated into my language, so the owner can read the customer.

The owner can override that with "always the customer language" or "always my language".

Tone is the system prompt. Presets are Polite, Formal, Warm, and Short. The owner can edit the prompt. The last 8 translated turns are sent with the next request so pronouns and orders stay in context. History lasts until the app closes.

A copy of the reply is written back to the clipboard and is not translated again.

## Company laptop

This tool runs on a company laptop. It must not install software, register a protocol, add an autostart entry, or write into the system profile (`AppData`, `~/.config`, `~/.local/share`).

- The Windows file is a zip of the executable. There is no NSIS installer and no MSI. WebView2 install mode is skip, so the app does not download or install WebView2. The window opens only when WebView2 is already on the laptop.
- The Linux file is an AppImage. There is no deb and no rpm.
- The webview profile, cache, and logs go in `app-data` beside the program. For an AppImage, that is the folder containing the AppImage file, not the temporary mount.
- `keys.env` stays in that same folder, next to `app-data`.
- Reading and writing the clipboard is the product. That is not an install.

Jev's checks are not a closed list. Do not add another check unless the owner asks. Language is reported, not used as a block list. Jev also answers whether the text is in my language, so a language outside the short code list still routes correctly.

## APIs

- Jev runs before DeepSeek on every clipboard text that the app considers.
- DeepSeek only translates. Do not ask DeepSeek to classify the clip, and do not ask Jev to produce the translation.
- Both calls belong in the Rust core. The window can accept a new key and send it once to Rust. It does not keep the key in the page after saving, and it does not write a key into a tracked file.
- The portable app stores keys in `keys.env` beside the program. On Linux AppImage, that is the folder containing the AppImage, not the temporary mount. Copy that file with the program when moving the app.
- `.env` in the repo is only a fallback for testing on this computer. A key in `keys.env` wins over `.env`. Do not invent a key, and do not write a real key into any tracked file, log, or workflow.
- Demo defaults, overridable from the environment: Jev model `jev-latest`, DeepSeek model `deepseek-flash`. Do not switch the DeepSeek model in code unless the owner asks.

## Stack

Confirmed by the owner:

- Core: Rust.
- Desktop shell: Tauri 2.
- UI: TypeScript with Svelte 5, built by Vite. Not SvelteKit. This is one desktop window, so a router app is extra structure.

Svelte 5 is the UI framework because the owner asked for something simple, able to update in realtime, and able to take animation.

Visual system: ABeam (navy and warm neutrals), recorded in `DESIGN.md`. Do not restyle unless the owner asks.

- Realtime: Svelte 5 updates the DOM from fine-grained `$state`. Streaming text, partial translations, and Tauri events can change that state directly. Do not buffer a finished result just to avoid a re-render.
- Animation: use `svelte/transition`, `svelte/animate`, and `svelte/motion` first. Do not add a second animation library until those cannot do the motion the owner asked for.
- Tauri events carry realtime payloads from Rust to the UI: the Jev decision first, then the DeepSeek translation if Jev allowed it. The UI does not poll Rust for live updates.

Do not switch the shell or the UI framework unless the owner asks.

## Build rule

Do not package this app on this PC.

Do not run `npm install`, `pnpm install`, `npm run build`, or `tauri build` here. Do not install system packages to compile the window.

The owner may ask for a unit test of the Rust decision code before a publish. That test is the only local compile. Portable Windows and Linux builds happen only in GitHub Actions. An agent does not push in order to start a build unless the owner asked to publish.

## CI

`.github/workflows/release.yml` is the only build path.

- It runs on `workflow_dispatch` and on a version tag `v*`. It does not build on every push to `main`.
- Matrix: `windows-latest` with `--no-bundle`, then a zip of `rt-translate.exe`. `ubuntu-22.04` with `--bundles appimage`. No macOS unless the owner asks.
- It uses `tauri-apps/tauri-action` and uploads the zip and the AppImage as workflow artifacts.
- A GitHub Release is created by the action only for a `v*` tag. Do not create a release unless the owner asks.
- The workflow must not contain API keys.

## Layout

- `src-tauri/` — Rust core, clipboard watcher, Jev, and DeepSeek
- `src/` — Svelte 5 UI
- `.github/workflows/release.yml` — the only build path
- `.env.example` — test key names. The real `.env`, `keys.env`, and `app-data/` stay untracked.

## Working in this repo

- Stay inside this repository.
- Do not add a framework, a shell, an OS target, or a feature the owner has not chosen.
- Do not commit or push unless the owner asks.
- Prefer editing this file when a decision changes, so the next session does not rediscover it.
