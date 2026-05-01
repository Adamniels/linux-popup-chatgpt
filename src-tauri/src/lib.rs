use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct OpenAiMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Debug, Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    messages: Vec<OpenAiMessage<'a>>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Option<Vec<Choice>>,
    error: Option<OpenAiErrorBody>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Option<MessageBody>,
}

#[derive(Debug, Deserialize)]
struct MessageBody {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAiErrorBody {
    message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChatSettings {
    /// Resolved model id (same value `send_chat` uses for the API).
    pub model: String,
}

/// Loads `$HOME/ai-popup/.env` so `OPENAI_API_KEY` / `OPENAI_MODEL` work without shell exports.
/// Values from the file override existing process environment (so the file wins over exports).
fn load_home_env_file() {
    let Some(home) = std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
    else {
        return;
    };
    let path = home.join("ai-popup").join(".env");
    if !path.is_file() {
        return;
    }
    match dotenvy::from_path_override(&path) {
        Ok(_) => {
            if cfg!(debug_assertions) {
                eprintln!("[ai-popup dev] loaded env from {}", path.display());
            }
        }
        Err(e) => {
            if cfg!(debug_assertions) {
                eprintln!("[ai-popup dev] could not load {}: {e}", path.display());
            }
        }
    }
}

fn openai_model_from_env() -> String {
    match std::env::var("OPENAI_MODEL") {
        Ok(s) => {
            let t = s.trim().to_string();
            if t.is_empty() {
                "gpt-4o-mini".to_string()
            } else {
                t
            }
        }
        Err(_) => "gpt-4o-mini".to_string(),
    }
}

#[tauri::command]
fn get_chat_settings() -> ChatSettings {
    ChatSettings {
        model: openai_model_from_env(),
    }
}

#[tauri::command]
async fn send_chat(messages: Vec<ChatMessage>) -> Result<String, String> {
    let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| {
        "OPENAI_API_KEY is not set. Put it in ~/ai-popup/.env (OPENAI_API_KEY=...) or export it in your environment."
            .to_string()
    })?;

    if api_key.trim().is_empty() {
        return Err("OPENAI_API_KEY is empty.".to_string());
    }

    let model_name = openai_model_from_env();

    let openai_messages: Vec<OpenAiMessage<'_>> = messages
        .iter()
        .map(|m| OpenAiMessage {
            role: match m.role {
                ChatRole::User => "user",
                ChatRole::Assistant => "assistant",
            },
            content: m.content.as_str(),
        })
        .collect();

    if openai_messages.is_empty() {
        return Err("No messages to send.".to_string());
    }

    if cfg!(debug_assertions) {
        eprintln!(
            "[ai-popup dev] POST chat/completions model={} turns={}",
            model_name,
            openai_messages.len()
        );
    }

    let body = ChatCompletionRequest {
        model: model_name.as_str(),
        messages: openai_messages,
    };

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {e}"))?;

    if !status.is_success() {
        if let Ok(parsed) = serde_json::from_str::<ChatCompletionResponse>(&text) {
            if let Some(err) = parsed.error {
                if let Some(msg) = err.message {
                    return Err(format!("OpenAI API error ({status}): {msg}"));
                }
            }
        }
        return Err(format!("OpenAI API error ({status}): {text}"));
    }

    let parsed: ChatCompletionResponse =
        serde_json::from_str(&text).map_err(|e| format!("Invalid JSON from OpenAI: {e}"))?;

    if let Some(err) = parsed.error {
        if let Some(msg) = err.message {
            return Err(format!("OpenAI error: {msg}"));
        }
    }

    let content = parsed
        .choices
        .as_ref()
        .and_then(|c| c.first())
        .and_then(|c| c.message.as_ref())
        .and_then(|m| m.content.as_ref())
        .cloned()
        .unwrap_or_default();

    if content.is_empty() {
        return Err("OpenAI returned an empty reply.".to_string());
    }

    Ok(content)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    load_home_env_file();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![send_chat, get_chat_settings])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
