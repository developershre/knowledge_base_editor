//! Vault-grounded AI Knowledge Assistant: RAG chunking/ranking, prompt building,
//! citation extraction, and protocol-based HTTP client for user-defined AI providers.

#[cfg(not(target_arch = "wasm32"))]
pub mod client;
pub mod retrieval;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[cfg(not(target_arch = "wasm32"))]
pub use client::send_chat_request;
#[cfg(not(target_arch = "wasm32"))]
pub use retrieval::collect_vault_docs;
pub use retrieval::{
    ContextChunk, VaultCorpusDoc, build_rag_prompt, chunk_document, extract_citations,
    retrieve_context,
};

/// Wire protocol used to talk to a user-configured AI provider endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ApiProtocol {
    /// Works with OpenAI, OpenRouter, Groq, DeepSeek, Mistral, Ollama, LM Studio, vLLM, etc.
    #[default]
    OpenAiCompatible,
    /// Google Gemini `generateContent` REST API.
    Gemini,
    /// Anthropic Messages REST API.
    Anthropic,
}

impl ApiProtocol {
    pub const ALL: [Self; 3] = [Self::OpenAiCompatible, Self::Gemini, Self::Anthropic];

    pub const fn code(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "openai_compatible",
            Self::Gemini => "gemini",
            Self::Anthropic => "anthropic",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "OpenAI-Compatible",
            Self::Gemini => "Gemini API",
            Self::Anthropic => "Anthropic API",
        }
    }

    pub const fn base_url_placeholder(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "https://api.openai.com/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            Self::Anthropic => "https://api.anthropic.com/v1",
        }
    }

    pub const fn model_placeholder(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "e.g. gpt-4o-mini, llama3.2, deepseek-chat",
            Self::Gemini => "e.g. gemini-3.5-flash-lite",
            Self::Anthropic => "e.g. claude-sonnet-4-20250514",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "gemini" => Self::Gemini,
            "anthropic" | "claude" => Self::Anthropic,
            _ => Self::OpenAiCompatible,
        }
    }
}

/// A user-defined AI provider configuration saved locally in app settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiProviderConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub protocol: ApiProtocol,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_true")]
    pub requires_api_key: bool,
}

fn default_true() -> bool {
    true
}

impl AiProviderConfig {
    pub fn display_name(&self) -> &str {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            self.protocol.label()
        } else {
            trimmed
        }
    }

    pub fn effective_base_url(&self) -> &str {
        self.base_url.trim().trim_end_matches('/')
    }

    pub fn effective_model(&self) -> &str {
        self.model.trim()
    }

    pub fn has_api_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    /// Returns a human-readable validation problem if this provider isn't ready for requests.
    pub fn validation_error(&self) -> Option<String> {
        if self.effective_base_url().is_empty() {
            return Some(format!(
                "Provider \"{}\" is missing a base URL. Edit it in Settings → AI Assistant.",
                self.display_name()
            ));
        }
        if self.effective_model().is_empty() {
            return Some(format!(
                "Provider \"{}\" is missing a model name. Edit it in Settings → AI Assistant.",
                self.display_name()
            ));
        }
        if self.requires_api_key && !self.has_api_key() {
            return Some(format!(
                "No API key configured for \"{}\". Add one in Settings → AI Assistant.",
                self.display_name()
            ));
        }
        None
    }

    pub fn is_ready(&self) -> bool {
        self.validation_error().is_none()
    }
}

/// Active request configuration combining the chosen user provider and RAG chunk limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiConfig {
    pub provider: AiProviderConfig,
    pub max_chunks: usize,
}

/// Which subset of the vault is searched for grounding context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AssistantScope {
    #[default]
    EntireVault,
    ActiveNote,
    ActiveFolder,
}

impl AssistantScope {
    pub const ALL: [Self; 3] = [Self::EntireVault, Self::ActiveNote, Self::ActiveFolder];

    pub const fn label(self) -> &'static str {
        match self {
            Self::EntireVault => "Vault",
            Self::ActiveNote => "Current note",
            Self::ActiveFolder => "Current folder",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatRole {
    User,
    Assistant,
}

/// A clickable source note cited in an assistant answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    pub title: String,
    pub rel_path: PathBuf,
}

/// Single turn in an assistant conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    pub citations: Vec<Citation>,
    pub provider_label: Option<String>,
    pub model_label: Option<String>,
}

impl ChatMessage {
    pub fn user(content: String) -> Self {
        Self {
            role: ChatRole::User,
            content,
            citations: Vec::new(),
            provider_label: None,
            model_label: None,
        }
    }

    pub fn assistant(
        content: String,
        citations: Vec<Citation>,
        provider_name: String,
        model: String,
    ) -> Self {
        Self {
            role: ChatRole::Assistant,
            content,
            citations,
            provider_label: Some(provider_name),
            model_label: Some(model),
        }
    }
}

#[derive(Debug, Error)]
pub enum AssistantError {
    #[error("No AI provider configured. Add one in Settings → AI Assistant.")]
    NoProviderConfigured,
    #[error("{0}")]
    InvalidConfig(String),
    #[error("No vault is currently open.")]
    NoVaultOpen,
    #[error("Request failed ({status}): {message}")]
    ApiError { status: u16, message: String },
    #[error("Network error: {0}")]
    Network(String),
    #[error("Empty response received from {0}.")]
    EmptyResponse(String),
    #[error("Failed to parse API response: {0}")]
    ParseError(String),
}
