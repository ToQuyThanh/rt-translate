mod pipeline;

use pipeline::{run as translate_with, Settings, Snapshot, Turn};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

struct Worker {
    tx: Sender<Msg>,
}

enum Msg {
    Translate {
        text: String,
        origin: String,
        force: bool,
        reply: Sender<Result<Turn, String>>,
    },
    ReadClipboard {
        reply: Sender<Result<Turn, String>>,
    },
    Copy {
        text: String,
        reply: Sender<Result<(), String>>,
    },
    SetSettings {
        settings: Settings,
        reply: Sender<Settings>,
    },
    Clear {
        reply: Sender<()>,
    },
    Get {
        reply: Sender<Snapshot>,
    },
    SaveKeys {
        jev_key: String,
        deepseek_key: String,
        reply: Sender<Result<Snapshot, String>>,
    },
    DirectReply,
}

const REPLY_SHORTCUT: &str = "Ctrl+Alt+C";

struct Desk {
    settings: Settings,
    history: Vec<Turn>,
    next_id: u64,
    suppress: String,
    last_clipboard: String,
    jev_key: String,
    deepseek_key: String,
    client: reqwest::blocking::Client,
}

#[tauri::command]
async fn translate_text(
    worker: tauri::State<'_, Worker>,
    text: String,
    force: bool,
) -> Result<Turn, String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::Translate {
            text,
            origin: "compose".into(),
            force,
            reply,
        })
        .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())?
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn translate_clipboard(worker: tauri::State<'_, Worker>) -> Result<Turn, String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::ReadClipboard { reply })
            .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())?
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn copy_reply(worker: tauri::State<'_, Worker>, text: String) -> Result<(), String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::Copy { text, reply })
            .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())?
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn set_settings(worker: tauri::State<'_, Worker>, settings: Settings) -> Result<Settings, String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::SetSettings { settings, reply })
            .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn clear_history(worker: tauri::State<'_, Worker>) -> Result<(), String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::Clear { reply })
            .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn save_keys(
    worker: tauri::State<'_, Worker>,
    jev_key: String,
    deepseek_key: String,
) -> Result<Snapshot, String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::SaveKeys {
            jev_key,
            deepseek_key,
            reply,
        })
        .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())?
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

#[tauri::command]
async fn get_state(worker: tauri::State<'_, Worker>) -> Result<Snapshot, String> {
    let tx = worker.tx.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (reply, rx) = mpsc::channel();
        tx.send(Msg::Get { reply })
            .map_err(|_| "The translator stopped.".to_string())?;
        rx.recv().map_err(|_| "The translator stopped.".to_string())
    })
    .await
    .map_err(|_| "The translator stopped.".to_string())?
}

fn absolute_dir(dir: &Path) -> PathBuf {
    if dir.is_absolute() {
        return dir.to_path_buf();
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(dir))
        .unwrap_or_else(|_| dir.to_path_buf())
}

/// Folder that holds the program the user launched.
/// An AppImage runs from a read-only mount, so this is the folder of the AppImage file.
fn program_folder() -> PathBuf {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        let path = PathBuf::from(appimage);
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                return absolute_dir(dir);
            }
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(absolute_dir))
        .unwrap_or_else(|| absolute_dir(Path::new(".")))
}

fn keys_file_path() -> PathBuf {
    program_folder().join("keys.env")
}

fn app_data_dir() -> PathBuf {
    program_folder().join("app-data")
}

fn parse_keys_file(text: &str) -> (Option<String>, Option<String>) {
    let mut jev = None;
    let mut deepseek = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_string();
        if value.is_empty() {
            continue;
        }
        match name.trim() {
            "TYPESAFE_API_KEY" => jev = Some(value),
            "DEEPSEEK_API_KEY" => deepseek = Some(value),
            _ => {}
        }
    }
    (jev, deepseek)
}

fn load_keys() -> (String, String) {
    let mut jev = std::env::var("TYPESAFE_API_KEY").unwrap_or_default();
    let mut deepseek = std::env::var("DEEPSEEK_API_KEY").unwrap_or_default();
    if let Ok(text) = std::fs::read_to_string(keys_file_path()) {
        let (file_jev, file_deepseek) = parse_keys_file(&text);
        if let Some(value) = file_jev {
            jev = value;
        }
        if let Some(value) = file_deepseek {
            deepseek = value;
        }
    }
    (jev, deepseek)
}

fn store_keys(jev: &str, deepseek: &str) -> Result<(), String> {
    let path = keys_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("Could not create the folder for keys: {err}"))?;
    }
    let body = format!(
        "TYPESAFE_API_KEY={}\nDEEPSEEK_API_KEY={}\n",
        jev.trim(),
        deepseek.trim()
    );
    std::fs::write(&path, body).map_err(|err| format!("Could not save keys: {err}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn load_dotenv() {
    let mut candidates = Vec::new();
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    candidates.push(manifest.join("../.env"));
    candidates.push(manifest.join(".env"));
    if let Ok(current) = std::env::current_dir() {
        candidates.push(current.join(".env"));
        if let Some(parent) = current.parent() {
            candidates.push(parent.join(".env"));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(PathBuf::from);
        for _ in 0..4 {
            let Some(current) = dir else {
                break;
            };
            candidates.push(current.join(".env"));
            dir = current.parent().map(PathBuf::from);
        }
    }
    for path in candidates {
        if path.is_file() {
            let _ = dotenvy::from_path(path);
            return;
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    load_dotenv();
    let (tx, rx) = mpsc::channel();
    let shortcut_tx = tx.clone();
    let shortcut_plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app, shortcut, event| {
            use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};
            if event.state != ShortcutState::Pressed {
                return;
            }
            if !shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::KeyC) {
                return;
            }
            let _ = app.emit("status", "Translating your copy into the customer language…");
            let _ = shortcut_tx.send(Msg::DirectReply);
        })
        .build();
    let mut context = tauri::generate_context!();
    // Absolute path beside the exe or AppImage. A relative path would point
    // inside the read-only AppImage mount, and the default would be the OS profile.
    let data_dir = app_data_dir();
    let _ = std::fs::create_dir_all(&data_dir);
    context.config_mut().app.app_directories_override =
        Some(tauri::utils::config::AppDirectoriesOverride::Root(data_dir));
    tauri::Builder::default()
        .plugin(shortcut_plugin)
        .manage(Worker { tx })
        .setup(move |app| {
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            if let Err(err) = app.global_shortcut().register("ctrl+alt+c") {
                let _ = app.emit(
                    "status",
                    format!("{REPLY_SHORTCUT} is already used by another program: {err}"),
                );
            }
            let handle = app.handle().clone();
            thread::spawn(move || worker_loop(handle, rx));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            translate_text,
            translate_clipboard,
            copy_reply,
            set_settings,
            clear_history,
            get_state,
            save_keys
        ])
        .run(context)
        .expect("error while running rt-translate");
}

fn worker_loop(app: AppHandle, rx: Receiver<Msg>) {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .expect("http client");
    let mut board = match arboard::Clipboard::new() {
        Ok(board) => Some(board),
        Err(err) => {
            let _ = app.emit("status", format!("Clipboard unavailable: {err}"));
            None
        }
    };
    let last_clipboard = board
        .as_mut()
        .and_then(|board| board.get_text().ok())
        .unwrap_or_default()
        .trim()
        .to_string();
    let (jev_key, deepseek_key) = load_keys();
    let mut desk = Desk {
        settings: Settings::default(),
        history: Vec::new(),
        next_id: 1,
        suppress: String::new(),
        last_clipboard,
        jev_key,
        deepseek_key,
        client,
    };
    let _ = app.emit(
        "status",
        format!("Copy a reply in your language, then press {REPLY_SHORTCUT}."),
    );

    loop {
        match rx.recv_timeout(Duration::from_millis(400)) {
            Ok(msg) => handle_msg(&app, &mut desk, board.as_mut(), msg),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                poll_clipboard(&app, &mut desk, board.as_mut());
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn handle_msg(
    app: &AppHandle,
    desk: &mut Desk,
    board: Option<&mut arboard::Clipboard>,
    msg: Msg,
) {
    match msg {
        Msg::Translate {
            text,
            origin,
            force,
            reply,
        } => {
            let turn = translate(app, desk, text, &origin, force, false);
            let _ = reply.send(Ok(turn));
        }
        Msg::ReadClipboard { reply } => {
            let result = match board {
                Some(board) => match board.get_text() {
                    Ok(text) => Ok(translate(app, desk, text, "clipboard", false, false)),
                    Err(err) => Err(format!("Could not read the clipboard: {err}")),
                },
                None => Err("Clipboard unavailable.".into()),
            };
            let _ = reply.send(result);
        }
        Msg::Copy { text, reply } => {
            let copied = text.trim().to_string();
            let result = if copied.is_empty() {
                Err("Nothing to copy.".into())
            } else {
                match board {
                    Some(board) => match board.set_text(copied.clone()) {
                        Ok(()) => {
                            desk.suppress = copied.clone();
                            desk.last_clipboard = copied;
                            Ok(())
                        }
                        Err(err) => Err(format!("Could not copy the reply: {err}")),
                    },
                    None => Err("Clipboard unavailable.".into()),
                }
            };
            let _ = reply.send(result);
        }
        Msg::SetSettings { settings, reply } => {
            desk.settings = settings;
            let _ = reply.send(desk.settings.clone());
        }
        Msg::Clear { reply } => {
            desk.history.clear();
            let _ = reply.send(());
            let _ = app.emit("status", "History cleared.");
        }
        Msg::Get { reply } => {
            let _ = reply.send(snapshot(desk));
        }
        Msg::SaveKeys {
            jev_key,
            deepseek_key,
            reply,
        } => {
            if !jev_key.trim().is_empty() {
                desk.jev_key = jev_key.trim().to_string();
            }
            if !deepseek_key.trim().is_empty() {
                desk.deepseek_key = deepseek_key.trim().to_string();
            }
            let result = if desk.jev_key.is_empty() && desk.deepseek_key.is_empty() {
                Err("Paste a key first.".into())
            } else {
                store_keys(&desk.jev_key, &desk.deepseek_key).map(|_| snapshot(desk))
            };
            let _ = reply.send(result);
        }
        Msg::DirectReply => reply_from_clipboard(app, desk, board),
    }
}

fn reply_from_clipboard(app: &AppHandle, desk: &mut Desk, board: Option<&mut arboard::Clipboard>) {
    let Some(board) = board else {
        let _ = app.emit("status", "Clipboard unavailable.");
        return;
    };
    let text = match board.get_text() {
        Ok(text) => text.trim().to_string(),
        Err(err) => {
            let _ = app.emit("status", format!("Could not read the clipboard: {err}"));
            return;
        }
    };
    if text.is_empty() {
        let _ = app.emit(
            "status",
            format!("Copy a reply in your language, then press {REPLY_SHORTCUT}."),
        );
        return;
    }
    if text == desk.suppress {
        let _ = app.emit("status", "That reply is already on the clipboard. Paste it.");
        return;
    }
    let cached = desk.history.iter().rev().find_map(|turn| {
        let ready = turn.source.trim() == text
            && turn.route_kind == "reply"
            && turn.error.is_none()
            && turn
                .translation
                .as_ref()
                .is_some_and(|item| !item.trim().is_empty());
        ready.then(|| {
            (
                turn.translation.clone().unwrap_or_default(),
                turn.output_language.clone(),
            )
        })
    });
    if let Some((translation, language)) = cached {
        place_reply(app, desk, board, &translation, &language);
        return;
    }
    let turn = translate(app, desk, text, "shortcut", true, true);
    if let Some(translation) = turn.translation.clone() {
        let language = turn.output_language.clone();
        place_reply(app, desk, board, &translation, &language);
    }
}

fn place_reply(
    app: &AppHandle,
    desk: &mut Desk,
    board: &mut arboard::Clipboard,
    translation: &str,
    language: &str,
) {
    match board.set_text(translation.to_string()) {
        Ok(()) => {
            desk.suppress = translation.to_string();
            desk.last_clipboard = translation.to_string();
            let _ = app.emit(
                "status",
                format!("Reply in {language} is on the clipboard. Paste it."),
            );
        }
        Err(err) => {
            let _ = app.emit(
                "status",
                format!("Translated, but the clipboard could not be updated: {err}"),
            );
        }
    }
}

fn snapshot(desk: &Desk) -> Snapshot {
    Snapshot {
        settings: desk.settings.clone(),
        history: desk.history.clone(),
        jev_key_set: !desk.jev_key.trim().is_empty(),
        deepseek_key_set: !desk.deepseek_key.trim().is_empty(),
    }
}

fn poll_clipboard(app: &AppHandle, desk: &mut Desk, board: Option<&mut arboard::Clipboard>) {
    let Some(board) = board else {
        return;
    };
    if !desk.settings.watch_clipboard {
        return;
    }
    let Ok(text) = board.get_text() else {
        return;
    };
    let text = text.trim().to_string();
    if text.is_empty() || text == desk.last_clipboard || text == desk.suppress {
        return;
    }
    if desk
        .history
        .last()
        .and_then(|turn| turn.translation.as_deref())
        .is_some_and(|translation| translation.trim() == text)
    {
        desk.last_clipboard = text;
        return;
    }
    translate(app, desk, text, "clipboard", false, false);
}

fn translate(
    app: &AppHandle,
    desk: &mut Desk,
    text: String,
    origin: &str,
    force: bool,
    direct_reply: bool,
) -> Turn {
    let trimmed = text.trim().to_string();
    if origin == "clipboard" {
        desk.last_clipboard = trimmed.clone();
    }
    let id = desk.next_id;
    desk.next_id += 1;
    let settings = desk.settings.clone();
    let history = desk.history.clone();
    let jev_key = desk.jev_key.clone();
    let deepseek_key = desk.deepseek_key.clone();
    let app_status = app.clone();
    let turn = translate_with(
        &desk.client,
        &settings,
        &history,
        &trimmed,
        origin,
        force,
        direct_reply,
        id,
        &jev_key,
        &deepseek_key,
        &|status| {
            let _ = app_status.emit("status", status);
        },
    );
    let status = if let Some(err) = &turn.error {
        err.clone()
    } else if turn.skipped {
        "Skipped. Jev read this as a user action, not a message.".into()
    } else if turn.route_kind == "reply" {
        format!("Reply in {} is ready to paste.", turn.output_language)
    } else {
        format!("Meaning in {}.", turn.output_language)
    };
    desk.history.push(turn.clone());
    if desk.history.len() > 30 {
        let extra = desk.history.len() - 30;
        desk.history.drain(0..extra);
    }
    let _ = app.emit("turn", &turn);
    let _ = app.emit("status", status);
    turn
}
