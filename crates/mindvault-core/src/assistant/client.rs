//! Multi-provider AI client:
//! - Gemini API via `gemini-genai`
//! - OpenAI & OpenAI-compatible endpoints via `async-openai`
//! - Anthropic Messages API via `reqwest`

use std::time::Duration;

use gemini_genai::interactions::{
    CreateInteractionRequestBody, CreateModelInteraction,
    GenerationConfig as InteractionGenerationConfig, InteractionsInput, Model as InteractionModel,
};
use gemini_genai::types::{Content, GenerateContentConfig, HttpOptions, Part};
use serde_json::{Value, json};

use super::{AiConfig, ApiProtocol, AssistantError, ChatMessage, ChatRole};

const REQUEST_TIMEOUT_SECS: u64 = 60;
const REQUEST_TIMEOUT_MS: i64 = 60_000;
const MAX_HISTORY_MESSAGES: usize = 12;
const MAX_ERROR_SNIPPET_CHARS: usize = 240;

/// Send a RAG-grounded chat conversation to the user's configured AI provider.
pub async fn send_chat_request(
    config: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, AssistantError> {
    if let Some(problem) = config.provider.validation_error() {
        return Err(AssistantError::InvalidConfig(problem));
    }

    let start = history.len().saturating_sub(MAX_HISTORY_MESSAGES);
    let window = &history[start..];

    match config.provider.protocol {
        ApiProtocol::Gemini => send_gemini(config, system_prompt, window).await,
        ApiProtocol::OpenAiCompatible => send_openai_compatible(config, system_prompt, window).await,
        ApiProtocol::Anthropic => send_anthropic(config, system_prompt, window).await,
    }
}

/// Split a user-provided Gemini base URL into `(base_url, api_version)` so `gemini-genai`
/// never duplicates `/v1beta/v1beta` or appends onto `/interactions` / `/models/...`.
fn split_gemini_base_url(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim().trim_end_matches('/');
    let trimmed = trimmed
        .strip_suffix("/openai")
        .unwrap_or(trimmed)
        .trim_end_matches('/');
    let trimmed = trimmed
        .split("/models/")
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches('/');
    let trimmed = trimmed
        .strip_suffix("/interactions")
        .unwrap_or(trimmed)
        .trim_end_matches('/');

    for ver in ["v1beta", "v1alpha", "v1"] {
        let suffix = format!("/{ver}");
        if let Some(host) = trimmed.strip_suffix(&suffix) {
            return (host.to_string(), Some(ver.to_string()));
        }
    }

    (trimmed.to_string(), Some("v1beta".to_string()))
}

fn openai_chat_completions_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        return trimmed.to_string();
    }
    if trimmed == "https://openrouter.ai" || trimmed == "https://openrouter.ai/api" {
        return "https://openrouter.ai/api/v1/chat/completions".to_string();
    }
    format!("{trimmed}/chat/completions")
}

fn is_reasoning_model(model: &str) -> bool {
    let m = model.trim().to_ascii_lowercase();
    m.starts_with("o1")
        || m.starts_with("o3")
        || m.starts_with("o4")
        || m.starts_with("gpt-5")
        || m.contains("/o1")
        || m.contains("/o3")
        || m.contains("/o4")
}

fn extract_suggested_gemini_model(err_msg: &str) -> Option<String> {
    let marker = "Please update your code to use models/";
    let idx = err_msg.find(marker)?;
    let rest = &err_msg[idx + marker.len()..];
    let candidate: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
        .collect();
    if candidate.is_empty() {
        None
    } else {
        Some(candidate)
    }
}

fn anthropic_endpoint(base_url: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if base.ends_with("/messages") {
        base.to_string()
    } else {
        format!("{base}/messages")
    }
}

fn body_snippet(raw: &str) -> String {
    let compact = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > MAX_ERROR_SNIPPET_CHARS {
        let mut s: String = compact.chars().take(MAX_ERROR_SNIPPET_CHARS).collect();
        s.push('…');
        s
    } else {
        compact
    }
}

fn extract_json_error(json: &Value) -> Option<String> {
    json.pointer("/error/message")
        .or_else(|| json.get("error"))
        .or_else(|| json.get("message"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(ToOwned::to_owned)
}

fn should_use_gemini_interactions(raw_base_url: &str, model: &str) -> bool {
    let base = raw_base_url.trim().trim_end_matches('/');
    base.ends_with("/interactions") || model.trim().to_ascii_lowercase().contains("gemini-live")
}

fn format_interactions_input(history: &[ChatMessage]) -> String {
    if history.len() == 1 {
        return history[0].content.clone();
    }
    let mut transcript = String::new();
    for m in history {
        let role = match m.role {
            ChatRole::User => "User",
            ChatRole::Assistant => "Assistant",
        };
        transcript.push_str(role);
        transcript.push_str(": ");
        transcript.push_str(&m.content);
        transcript.push_str("\n\n");
    }
    transcript.trim().to_string()
}

async fn send_gemini_interactions(
    client: &gemini_genai::Client,
    provider_name: &str,
    display_base: &str,
    model: &str,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, AssistantError> {
    let input = format_interactions_input(history);
    let body = CreateInteractionRequestBody::CreateModelInteraction(CreateModelInteraction {
        model: Some(InteractionModel::Unknown(model.to_string())),
        input: Some(InteractionsInput::Text(input)),
        system_instruction: Some(system_prompt.to_string()),
        generation_config: Some(InteractionGenerationConfig {
            temperature: Some(0.3),
            ..Default::default()
        }),
        ..Default::default()
    });

    let interaction = client
        .interactions()
        .create(&body)
        .await
        .map_err(|e| {
            AssistantError::Network(format!(
                "{e} (interactions API, base URL: {display_base}, model: {model})"
            ))
        })?;

    let text = interaction.output_text.unwrap_or_default();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(AssistantError::EmptyResponse(provider_name.to_string()));
    }
    Ok(trimmed.to_string())
}

async fn send_gemini(
    config: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, AssistantError> {
    let p = &config.provider;
    let raw_base = p.effective_base_url();
    let (base_url, api_version) = split_gemini_base_url(raw_base);

    let http_options = HttpOptions {
        base_url: (!base_url.is_empty()).then_some(base_url),
        api_version,
        timeout: Some(REQUEST_TIMEOUT_MS),
        ..Default::default()
    };

    let display_base = match (&http_options.base_url, &http_options.api_version) {
        (Some(b), Some(v)) if !v.is_empty() => format!("{b}/{v}"),
        (Some(b), _) => b.clone(),
        _ => "https://generativelanguage.googleapis.com/v1beta".to_string(),
    };

    let client = gemini_genai::Client::builder()
        .api_key(p.api_key.trim())
        .http_options(http_options)
        .build()
        .map_err(|e| AssistantError::InvalidConfig(e.to_string()))?;

    let raw_model = p.effective_model();
    let model = if raw_model.eq_ignore_ascii_case("gemini-2.5-flash-lite") {
        "gemini-3.5-flash-lite".to_string()
    } else {
        raw_model.to_string()
    };

    // Route directly to the Interactions API when the URL or model requires it.
    if should_use_gemini_interactions(raw_base, &model) {
        return send_gemini_interactions(
            &client,
            p.display_name(),
            &display_base,
            &model,
            system_prompt,
            history,
        )
        .await;
    }

    let contents: Vec<Content> = history
        .iter()
        .map(|m| {
            let role = match m.role {
                ChatRole::User => "user",
                ChatRole::Assistant => "model",
            };
            Content {
                role: Some(role.to_string()),
                parts: Some(vec![Part {
                    text: Some(m.content.clone()),
                    ..Default::default()
                }]),
            }
        })
        .collect();

    let gen_config = GenerateContentConfig {
        system_instruction: Some(Content {
            role: None,
            parts: Some(vec![Part {
                text: Some(system_prompt.to_string()),
                ..Default::default()
            }]),
        }),
        temperature: Some(0.3),
        ..Default::default()
    };

    match client
        .models()
        .generate_content(&model, contents.clone(), Some(gen_config.clone()))
        .await
    {
        Ok(response) => {
            let text = response.text().unwrap_or_default();
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Err(AssistantError::EmptyResponse(
                    p.display_name().to_string(),
                ));
            }
            Ok(trimmed.to_string())
        }
        Err(err) if err.to_string().contains("Interactions API") => {
            match send_gemini_interactions(
                &client,
                p.display_name(),
                &display_base,
                &model,
                system_prompt,
                history,
            )
            .await
            {
                Ok(text) => Ok(text),
                Err(e) => {
                    if let Some(suggested) = extract_suggested_gemini_model(&e.to_string()) {
                        if suggested != model {
                            return send_gemini_interactions(
                                &client,
                                p.display_name(),
                                &display_base,
                                &suggested,
                                system_prompt,
                                history,
                            )
                            .await;
                        }
                    }
                    Err(e)
                }
            }
        }
        Err(err) => {
            let msg = err.to_string();
            if let Some(suggested) = extract_suggested_gemini_model(&msg) {
                if suggested != model {
                    if let Ok(resp) = client
                        .models()
                        .generate_content(&suggested, contents, Some(gen_config))
                        .await
                    {
                        let text = resp.text().unwrap_or_default();
                        let trimmed = text.trim();
                        if !trimmed.is_empty() {
                            return Ok(trimmed.to_string());
                        }
                    }
                }
            }
            Err(AssistantError::Network(format!(
                "{msg} (base URL: {display_base}, model: {model})"
            )))
        }
    }
}

fn extract_openai_choice_text(json: &Value) -> String {
    let Some(choice) = json
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
    else {
        return String::new();
    };
    if let Some(content) = choice.pointer("/message/content") {
        if let Some(s) = content.as_str() {
            if !s.trim().is_empty() {
                return s.trim().to_string();
            }
        } else if let Some(parts) = content.as_array() {
            let joined: String = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("");
            if !joined.trim().is_empty() {
                return joined.trim().to_string();
            }
        }
    }
    if let Some(reasoning) = choice
        .pointer("/message/reasoning_content")
        .and_then(Value::as_str)
    {
        if !reasoning.trim().is_empty() {
            return reasoning.trim().to_string();
        }
    }
    if let Some(text) = choice.get("text").and_then(Value::as_str) {
        if !text.trim().is_empty() {
            return text.trim().to_string();
        }
    }
    String::new()
}

async fn post_openai_chat(
    http: &reqwest::Client,
    url: &str,
    api_key: &str,
    body: &Value,
) -> Result<Value, AssistantError> {
    let mut req = http.post(url).header("content-type", "application/json");
    if !api_key.is_empty() {
        req = req.bearer_auth(api_key);
    }
    if url.contains("openrouter.ai") {
        req = req
            .header("HTTP-Referer", "https://orynthia.app")
            .header("X-Title", "Orynthia");
    }
    let resp = req
        .json(body)
        .send()
        .await
        .map_err(|e| AssistantError::Network(format!("{e} (endpoint: {url})")))?;
    read_json_response(resp, url).await
}

async fn send_openai_compatible(
    config: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, AssistantError> {
    let p = &config.provider;
    let url = openai_chat_completions_url(p.effective_base_url());
    let model = p.effective_model().to_string();

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|e| AssistantError::Network(e.to_string()))?;

    let mut messages: Vec<Value> = Vec::with_capacity(history.len() + 1);
    messages.push(json!({
        "role": "system",
        "content": system_prompt
    }));
    for m in history {
        let role = match m.role {
            ChatRole::User => "user",
            ChatRole::Assistant => "assistant",
        };
        messages.push(json!({
            "role": role,
            "content": m.content
        }));
    }

    let api_key = if !p.requires_api_key && p.api_key.trim().is_empty() {
        ""
    } else {
        p.api_key.trim()
    };

    let mut body = json!({
        "model": model,
        "messages": messages,
    });
    if !is_reasoning_model(&model) {
        body["temperature"] = json!(0.3);
    }

    let json = match post_openai_chat(&http, &url, api_key, &body).await {
        Ok(v) => v,
        Err(AssistantError::ApiError {
            status,
            ref message,
        }) if status == 400 && message.to_ascii_lowercase().contains("temperature") => {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("temperature");
            }
            post_openai_chat(&http, &url, api_key, &body).await?
        }
        Err(e) => return Err(e),
    };

    let text = extract_openai_choice_text(&json);
    if text.is_empty() {
        return Err(AssistantError::EmptyResponse(
            p.display_name().to_string(),
        ));
    }
    Ok(text)
}

async fn read_json_response(resp: reqwest::Response, url: &str) -> Result<Value, AssistantError> {
    let status = resp.status();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    let raw = resp
        .text()
        .await
        .map_err(|e| AssistantError::Network(format!("Failed reading response from {url}: {e}")))?;

    if !status.is_success() {
        let message = serde_json::from_str::<Value>(&raw)
            .ok()
            .and_then(|j| extract_json_error(&j))
            .unwrap_or_else(|| {
                let snip = body_snippet(&raw);
                if snip.is_empty() {
                    format!("Empty error response from {url}")
                } else {
                    format!("{snip} (from {url})")
                }
            });
        return Err(AssistantError::ApiError {
            status: status.as_u16(),
            message,
        });
    }

    if raw.trim().is_empty() {
        return Err(AssistantError::ParseError(format!(
            "Empty response body (HTTP {status}) from {url}."
        )));
    }

    serde_json::from_str::<Value>(&raw).map_err(|e| {
        let snip = body_snippet(&raw);
        let hint = if content_type.contains("text/html") || snip.starts_with('<') {
            " — check that your Base URL points to the API endpoint (e.g. ends with /v1)."
        } else {
            ""
        };
        AssistantError::ParseError(format!(
            "{e} (HTTP {status}, {content_type}) from {url}: {snip}{hint}"
        ))
    })
}

async fn send_anthropic(
    config: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, AssistantError> {
    let p = &config.provider;
    let url = anthropic_endpoint(p.effective_base_url());

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|e| AssistantError::Network(e.to_string()))?;

    let messages: Vec<Value> = history
        .iter()
        .map(|m| {
            let role = match m.role {
                ChatRole::User => "user",
                ChatRole::Assistant => "assistant",
            };
            json!({
                "role": role,
                "content": m.content
            })
        })
        .collect();

    let body = json!({
        "model": p.effective_model(),
        "max_tokens": 2048,
        "temperature": 0.3,
        "system": system_prompt,
        "messages": messages
    });

    let mut req = client
        .post(&url)
        .header("anthropic-version", "2023-06-01")
        .json(&body);
    if p.has_api_key() {
        req = req.header("x-api-key", p.api_key.trim());
    }

    let resp = req
        .send()
        .await
        .map_err(|e| AssistantError::Network(e.to_string()))?;

    let json = read_json_response(resp, &url).await?;

    let text = json
        .get("content")
        .and_then(Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|b| b.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(AssistantError::EmptyResponse(
            p.display_name().to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_provider_endpoints_without_duplication() {
        assert_eq!(
            openai_chat_completions_url("https://api.openai.com/v1/"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            openai_chat_completions_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            openai_chat_completions_url("https://openrouter.ai/api"),
            "https://openrouter.ai/api/v1/chat/completions"
        );
        assert_eq!(
            anthropic_endpoint("https://api.anthropic.com/v1/messages"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            split_gemini_base_url("https://generativelanguage.googleapis.com/v1beta/"),
            (
                "https://generativelanguage.googleapis.com".to_string(),
                Some("v1beta".to_string())
            )
        );
        assert_eq!(
            split_gemini_base_url("https://generativelanguage.googleapis.com/v1beta/interactions"),
            (
                "https://generativelanguage.googleapis.com".to_string(),
                Some("v1beta".to_string())
            )
        );
        assert_eq!(
            split_gemini_base_url(
                "https://generativelanguage.googleapis.com/v1/models/gemini-2.5-flash:generateContent"
            ),
            (
                "https://generativelanguage.googleapis.com".to_string(),
                Some("v1".to_string())
            )
        );
    }

    #[test]
    fn detects_gemini_interactions_route() {
        assert!(should_use_gemini_interactions(
            "https://generativelanguage.googleapis.com/v1beta/interactions",
            "gemini-2.5-flash"
        ));
        assert!(should_use_gemini_interactions(
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-live-1"
        ));
        assert!(!should_use_gemini_interactions(
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-2.5-flash"
        ));
    }

    #[test]
    fn truncates_error_snippets_cleanly() {
        let long = "a ".repeat(200);
        let snip = body_snippet(&long);
        assert!(snip.ends_with('…'));
        assert!(snip.chars().count() <= MAX_ERROR_SNIPPET_CHARS + 1);
    }
}
