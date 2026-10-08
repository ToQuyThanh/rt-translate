use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const DEFAULT_PROMPT: &str = "\
You help someone talk with customers in another language.
Translate naturally. Keep prices, dates, names, order numbers, and product names exact.
Use the conversation history to understand pronouns and which order or product is meant.
Tone: polite, warm, and concise, the way a careful shop owner writes in chat.
Output only the translation, ready to paste. No labels, no quotes, no explanation.";

const MAX_CHARS: usize = 8_000;
const HISTORY_TURNS: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub target_language: String,
    pub my_language: String,
    pub system_prompt: String,
    pub direction: String,
    pub watch_clipboard: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            target_language: "English".into(),
            my_language: "Vietnamese".into(),
            system_prompt: DEFAULT_PROMPT.into(),
            direction: "auto".into(),
            watch_clipboard: true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Turn {
    pub id: u64,
    pub origin: String,
    pub source: String,
    pub detected_language: String,
    pub action: String,
    pub action_confidence: f64,
    pub language_confidence: f64,
    pub output_language: String,
    pub route_kind: String,
    pub translation: Option<String>,
    pub skipped: bool,
    pub error: Option<String>,
    pub created_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Settings,
    pub history: Vec<Turn>,
    pub jev_key_set: bool,
    pub deepseek_key_set: bool,
}

pub struct Route {
    pub output_language: String,
    pub kind: &'static str,
}

/// `auto`: text in my language becomes a customer reply. Anything else is translated into my language.
pub fn route(direction: &str, in_my_language: bool, target: &str, mine: &str) -> Route {
    let target = filled(target, "English");
    let mine = filled(mine, "Vietnamese");
    let to_customer = match direction {
        "customer" => true,
        "mine" | "vietnamese" => false,
        _ => in_my_language,
    };
    if to_customer {
        Route {
            output_language: target.to_string(),
            kind: "reply",
        }
    } else {
        Route {
            output_language: mine.to_string(),
            kind: "reading",
        }
    }
}

fn filled<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() { fallback } else { trimmed }
}

pub fn run(
    client: &reqwest::blocking::Client,
    settings: &Settings,
    history: &[Turn],
    source: &str,
    origin: &str,
    force: bool,
    direct_reply: bool,
    id: u64,
    jev_key: &str,
    deepseek_key: &str,
    on_status: &dyn Fn(&str),
) -> Turn {
    let source = clip(source);
    let now = now_ms();
    if source.is_empty() {
        return Turn {
            id,
            origin: origin.into(),
            source,
            detected_language: "other".into(),
            action: "skip".into(),
            action_confidence: 1.0,
            language_confidence: 0.0,
            output_language: String::new(),
            route_kind: "reading".into(),
            translation: None,
            skipped: true,
            error: Some("Nothing to translate.".into()),
            created_ms: now,
        };
    }

    if direct_reply {
        return translate_direct(client, settings, history, &source, origin, id, deepseek_key, now, on_status);
    }

    on_status("Jev is reading the copy…");
    let decision = match ask_jev(client, &source, &settings.my_language, jev_key) {
        Ok(decision) => decision,
        Err(err) => {
            if !force {
                return Turn {
                    id,
                    origin: origin.into(),
                    source,
                    detected_language: "other".into(),
                    action: "skip".into(),
                    action_confidence: 0.0,
                    language_confidence: 0.0,
                    output_language: String::new(),
                    route_kind: "reading".into(),
                    translation: None,
                    skipped: true,
                    error: Some(err),
                    created_ms: now,
                };
            }
            Decision {
                action: "translate".into(),
                action_confidence: 0.0,
                language: "other".into(),
                language_confidence: 0.0,
                in_my_language: origin == "compose",
            }
        }
    };

    let chosen = route(
        &settings.direction,
        decision.in_my_language,
        &settings.target_language,
        &settings.my_language,
    );
    if decision.action == "skip" && !force {
        return Turn {
            id,
            origin: origin.into(),
            source,
            detected_language: decision.language,
            action: decision.action,
            action_confidence: decision.action_confidence,
            language_confidence: decision.language_confidence,
            output_language: chosen.output_language,
            route_kind: chosen.kind.into(),
            translation: None,
            skipped: true,
            error: None,
            created_ms: now,
        };
    }

    on_status("DeepSeek is translating…");
    match ask_deepseek(
        client,
        settings,
        history,
        &source,
        &decision.language,
        &chosen,
        deepseek_key,
    ) {
        Ok(translation) => Turn {
            id,
            origin: origin.into(),
            source,
            detected_language: decision.language,
            action: "translate".into(),
            action_confidence: decision.action_confidence,
            language_confidence: decision.language_confidence,
            output_language: chosen.output_language,
            route_kind: chosen.kind.into(),
            translation: Some(translation),
            skipped: false,
            error: None,
            created_ms: now,
        },
        Err(err) => Turn {
            id,
            origin: origin.into(),
            source,
            detected_language: decision.language,
            action: "translate".into(),
            action_confidence: decision.action_confidence,
            language_confidence: decision.language_confidence,
            output_language: chosen.output_language,
            route_kind: chosen.kind.into(),
            translation: None,
            skipped: false,
            error: Some(err),
            created_ms: now,
        },
    }
}

struct Decision {
    action: String,
    action_confidence: f64,
    language: String,
    language_confidence: f64,
    in_my_language: bool,
}

fn ask_jev(
    client: &reqwest::blocking::Client,
    source: &str,
    my_language: &str,
    key: &str,
) -> Result<Decision, String> {
    let key = require_key(key, "Jev")?;
    let model = env_or("JEV_MODEL", "jev-latest");
    let base = env_or("TYPESAFE_BASE_URL", "https://api.typesafe.ai");
    let url = format!("{}/v1/systemone", base.trim_end_matches('/'));
    let body = json!({
        "model": model,
        "state": source,
        "questions": {
            "action": {
                "type": "choice",
                "instructions": "Is this text something to translate for a customer conversation, or only an incidental user action?",
                "criteria": {
                    "translate": "A message, sentence, question, or reply a person would read or send. Includes a draft the user wrote in their own language to a customer.",
                    "skip": "Not a message: a password, a lone URL, a file path, a keyboard shortcut, a single UI label, random tokens, or an accidental copy with no communicative meaning."
                }
            },
            "language": {
                "type": "choice",
                "instructions": "What language is this text mainly written in?",
                "criteria": {
                    "vi": "Vietnamese",
                    "en": "English",
                    "zh": "Chinese",
                    "ja": "Japanese",
                    "ko": "Korean",
                    "fr": "French",
                    "th": "Thai",
                    "es": "Spanish",
                    "de": "German",
                    "id": "Indonesian",
                    "other": "Another language or a mix"
                }
            },
            "in_my_language": {
                "type": "noul",
                "instructions": format!(
                    "Is this text written in the user's language ({})? Treat other names and dialects of that same language as a match.",
                    filled(my_language, "Vietnamese")
                )
            }
        }
    });

    let value = post_json(client, &url, &key, body)?;
    parse_jev(&value, my_language).ok_or_else(|| "Jev returned a decision this app could not read.".into())
}

fn translate_direct(
    client: &reqwest::blocking::Client,
    settings: &Settings,
    history: &[Turn],
    source: &str,
    origin: &str,
    id: u64,
    deepseek_key: &str,
    now: u64,
    on_status: &dyn Fn(&str),
) -> Turn {
    let chosen = route("customer", true, &settings.target_language, &settings.my_language);
    let detected = filled(&settings.my_language, "Vietnamese").to_string();
    on_status("Translating into the customer language…");
    match ask_deepseek(client, settings, history, source, &detected, &chosen, deepseek_key) {
        Ok(translation) => Turn {
            id,
            origin: origin.into(),
            source: source.into(),
            detected_language: detected,
            action: "translate".into(),
            action_confidence: 1.0,
            language_confidence: 1.0,
            output_language: chosen.output_language,
            route_kind: chosen.kind.into(),
            translation: Some(translation),
            skipped: false,
            error: None,
            created_ms: now,
        },
        Err(err) => Turn {
            id,
            origin: origin.into(),
            source: source.into(),
            detected_language: detected,
            action: "translate".into(),
            action_confidence: 1.0,
            language_confidence: 1.0,
            output_language: chosen.output_language,
            route_kind: chosen.kind.into(),
            translation: None,
            skipped: false,
            error: Some(err),
            created_ms: now,
        },
    }
}

fn ask_deepseek(
    client: &reqwest::blocking::Client,
    settings: &Settings,
    history: &[Turn],
    source: &str,
    detected: &str,
    chosen: &Route,
    key: &str,
) -> Result<String, String> {
    let key = require_key(key, "DeepSeek")?;
    let model = env_or("DEEPSEEK_MODEL", "deepseek-flash");
    let base = env_or("DEEPSEEK_BASE_URL", "https://api.deepseek.com");
    let url = format!("{}/chat/completions", base.trim_end_matches('/'));

    let mut messages = Vec::new();
    let prompt = {
        let custom = settings.system_prompt.trim();
        if custom.is_empty() {
            DEFAULT_PROMPT
        } else {
            custom
        }
    };
    messages.push(json!({
        "role": "system",
        "content": format!(
            "{prompt}\n\nRules you must follow:\n- Output only the translation, ready to paste.\n- Do not add notes, labels, or quotes.\n- Keep names, prices, dates, order numbers, and product names exact.\n- Use the earlier turns as the conversation so far."
        )
    }));

    for turn in history.iter().rev().filter(|turn| turn.translation.is_some()).take(HISTORY_TURNS).collect::<Vec<_>>().into_iter().rev() {
        messages.push(json!({
            "role": "user",
            "content": user_payload(&turn.source, &turn.detected_language, &turn.output_language)
        }));
        messages.push(json!({
            "role": "assistant",
            "content": turn.translation.clone().unwrap_or_default()
        }));
    }
    messages.push(json!({
        "role": "user",
        "content": user_payload(source, detected, &chosen.output_language)
    }));

    let body = json!({
        "model": model,
        "temperature": 0.3,
        "messages": messages
    });
    let value = post_json(client, &url, &key, body)?;
    value
        .pointer("/choices/0/message/content")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "DeepSeek returned an empty translation.".into())
}

fn user_payload(source: &str, detected: &str, output_language: &str) -> String {
    let detected = language_name(detected);
    format!(
        "Source language: {detected}\nWrite the translation in: {output_language}\nText:\n{source}"
    )
}

fn post_json(
    client: &reqwest::blocking::Client,
    url: &str,
    key: &str,
    body: Value,
) -> Result<Value, String> {
    let response = client
        .post(url)
        .bearer_auth(key)
        .json(&body)
        .send()
        .map_err(|err| format!("Request failed: {err}"))?;
    let status = response.status();
    let text = response
        .text()
        .map_err(|err| format!("Could not read the response: {err}"))?;
    if !status.is_success() {
        let detail = text.chars().take(280).collect::<String>();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(format!("The API rejected the key ({status})."));
        }
        return Err(format!("The API returned {status}. {detail}"));
    }
    serde_json::from_str(&text).map_err(|_| "The API returned JSON this app could not read.".into())
}

fn parse_jev(value: &Value, mine: &str) -> Option<Decision> {
    let answers = value
        .get("answers")
        .or_else(|| value.pointer("/result/answers"))
        .or_else(|| value.pointer("/data/answers"))?;
    let (action, action_confidence) = choice_of(answers, "action")?;
    let (language, language_confidence) = choice_of(answers, "language")
        .unwrap_or_else(|| ("other".into(), 0.0));
    let in_my_language = noul_of(answers, "in_my_language")
        .map(|yes| yes >= 0.6)
        .unwrap_or_else(|| same_language(&language, mine));
    let action = if action == "skip" { "skip" } else { "translate" };
    Some(Decision {
        action: action.into(),
        action_confidence,
        language,
        language_confidence,
        in_my_language,
    })
}

fn noul_of(answers: &Value, key: &str) -> Option<f64> {
    let node = answers.get(key)?;
    node.get("noul")
        .or_else(|| node.get("probability"))
        .and_then(|item| item.as_f64())
}

fn same_language(detected: &str, mine: &str) -> bool {
    let mine = normalize(mine);
    if mine.is_empty() {
        return detected.eq_ignore_ascii_case("vi");
    }
    language_aliases(detected)
        .into_iter()
        .any(|name| normalize(&name) == mine)
}

fn choice_of(answers: &Value, key: &str) -> Option<(String, f64)> {
    let node = answers.get(key)?;
    let label = node
        .get("choice")
        .or_else(|| node.get("value"))
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())?;
    let confidence = node
        .get("confidence")
        .and_then(|item| item.as_f64())
        .unwrap_or(0.0);
    Some((label.to_string(), confidence))
}

pub fn language_name(code: &str) -> String {
    match code {
        "vi" => "Vietnamese".into(),
        "en" => "English".into(),
        "zh" => "Chinese".into(),
        "ja" => "Japanese".into(),
        "ko" => "Korean".into(),
        "fr" => "French".into(),
        "th" => "Thai".into(),
        "es" => "Spanish".into(),
        "de" => "German".into(),
        "id" => "Indonesian".into(),
        "other" => "mixed or unknown".into(),
        other => other.to_string(),
    }
}

fn language_aliases(code: &str) -> Vec<String> {
    let extra: &[&str] = match code {
        "vi" => &["vietnamese", "tiếng việt", "tieng viet", "vn"],
        "en" => &["english", "tiếng anh", "tieng anh"],
        "zh" => &["chinese", "中文", "tiếng trung", "tieng trung"],
        "ja" => &["japanese", "日本語", "tiếng nhật", "tieng nhat"],
        "ko" => &["korean", "한국어", "tiếng hàn", "tieng han"],
        "fr" => &["french", "français", "tiếng pháp", "tieng phap"],
        "th" => &["thai", "ไทย", "tiếng thái", "tieng thai"],
        "es" => &["spanish", "español"],
        "de" => &["german", "deutsch"],
        "id" => &["indonesian", "bahasa indonesia"],
        _ => &[],
    };
    let mut names = vec![code.to_string(), language_name(code)];
    names.extend(extra.iter().map(|item| (*item).to_string()));
    names
}

fn normalize(value: &str) -> String {
    value.trim().to_lowercase()
}

fn require_key<'a>(key: &'a str, which: &str) -> Result<&'a str, String> {
    let key = key.trim();
    if key.is_empty() {
        Err(format!(
            "Add your {which} key in the app. A .env file is only for testing on this computer."
        ))
    } else {
        Ok(key)
    }
}

fn env_or(name: &str, fallback: &str) -> String {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => value,
        _ => fallback.to_string(),
    }
}

fn clip(source: &str) -> String {
    let trimmed = source.trim();
    if trimmed.chars().count() <= MAX_CHARS {
        return trimmed.to_string();
    }
    let mut end = trimmed.len();
    let mut count = 0;
    for (index, _) in trimmed.char_indices() {
        if count == MAX_CHARS {
            end = index;
            break;
        }
        count += 1;
    }
    format!("{}\n[truncated]", &trimmed[..end])
}

fn now_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_routes_my_language_to_the_customer_language() {
        let chosen = route("auto", true, "Japanese", "French");
        assert_eq!(chosen.kind, "reply");
        assert_eq!(chosen.output_language, "Japanese");
    }

    #[test]
    fn auto_routes_other_languages_into_my_language() {
        let chosen = route("auto", false, "Japanese", "French");
        assert_eq!(chosen.kind, "reading");
        assert_eq!(chosen.output_language, "French");
    }

    #[test]
    fn shortcut_always_uses_the_customer_language() {
        let chosen = route("customer", false, "English", "Vietnamese");
        assert_eq!(chosen.kind, "reply");
        assert_eq!(chosen.output_language, "English");
    }

    #[test]
    fn pasted_language_is_used_for_the_reply() {
        let chosen = route("customer", false, "  Tiếng Nhật  ", "Vietnamese");
        assert_eq!(chosen.output_language, "Tiếng Nhật");
    }

    #[test]
    fn french_matches_the_french_name() {
        assert!(same_language("fr", "Tiếng Pháp"));
        assert!(!same_language("en", "French"));
    }

    #[test]
    fn jev_choice_is_read_from_answers() {
        let value = json!({
            "answers": {
                "action": { "choice": "translate", "confidence": 0.91 },
                "language": { "choice": "vi", "confidence": 0.8 },
                "in_my_language": { "noul": 0.2 }
            }
        });
        let decision = parse_jev(&value, "Vietnamese").unwrap();
        assert_eq!(decision.action, "translate");
        assert_eq!(decision.language, "vi");
        assert!(!decision.in_my_language);
    }
}
