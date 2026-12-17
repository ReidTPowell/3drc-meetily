//! Saved connection presets. Credentials never belong in source or release artifacts.
use crate::{database::repositories::setting::SettingsRepository, state::AppState, summary::CustomOpenAIConfig};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModelOption {
    pub id: String,
    pub name: String,
}

pub fn models_url(endpoint: &str) -> Result<reqwest::Url, String> {
    let mut url = reqwest::Url::parse(endpoint.trim()).map_err(|_| "Enter a valid API base URL.")?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none()
        || !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() {
        return Err("Use an HTTP or HTTPS API base URL without credentials, query parameters or fragments.".into());
    }
    url.set_path(&format!("{}/models", url.path().trim_end_matches('/')));
    Ok(url)
}

pub fn connection_http_error(status: reqwest::StatusCode) -> String {
    match status.as_u16() {
        401 => "API key was rejected (401). Check the key for this connection.".into(),
        403 => "Access denied (403). Check API access and the provider's network requirements.".into(),
        404 => "Model or API route not found (404). Load models and choose the exact model ID from this provider.".into(),
        429 => "The provider's usage allowance or rate limit was reached (429).".into(),
        _ => format!("Provider request failed ({}). Check the selected model and connection settings.", status.as_u16()),
    }
}

pub fn parse_models(value: &serde_json::Value) -> Result<Vec<ModelOption>, String> {
    let items = value.get("data").or_else(|| value.get("models")).unwrap_or(value)
        .as_array().ok_or("The endpoint did not return a model list. Check the API base URL and sign-in.")?;
    let mut models = std::collections::BTreeMap::new();
    for item in items {
        let Some(id) = item.get("id").and_then(|v| v.as_str()).or_else(|| item.as_str()) else { continue };
        let lower = id.to_ascii_lowercase();
        if id.is_empty() || id.len() > 200 || id.chars().any(char::is_control)
            || item.get("hidden").and_then(|v| v.as_bool()) == Some(true)
            || ["embedding", "gpt-image", "whisper", "tts-", "dall-e", "transcribe"].iter().any(|part| lower.contains(part)) { continue; }
        let name = item.get("name").or_else(|| item.get("displayName")).and_then(|v| v.as_str())
            .filter(|name| !name.is_empty() && name.len() <= 300 && !name.chars().any(char::is_control)).unwrap_or(id);
        models.insert(id.to_string(), ModelOption { id: id.into(), name: name.into() });
    }
    if models.is_empty() { return Err("No text models are available for this connection.".into()); }
    Ok(models.into_values().collect())
}

#[tauri::command]
pub async fn list_connection_models(endpoint: String, api_key: Option<String>, preset: Option<String>) -> Result<Vec<ModelOption>, String> {
    if let Some(id) = preset {
        validate_profile(&id, &CustomOpenAIConfig { endpoint: endpoint.clone(), api_key: None, model: "discovery".into(), max_tokens: None, temperature: None, top_p: None })?;
    }
    let url = models_url(&endpoint)?;
    let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(40)).build().map_err(|_| "Cannot create a connection client.")?;
    let mut request = client.get(url);
    if let Some(key) = api_key.filter(|key| !key.trim().is_empty()) { request = request.bearer_auth(key.trim()); }
    let mut response = request.send().await.map_err(|_| "Could not load models. Check the endpoint, network connection and API access.")?;
    if !response.status().is_success() { return Err(connection_http_error(response.status())); }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Could not read the model list.")? {
        if bytes.len() + chunk.len() > 2 * 1024 * 1024 { return Err("The provider model list exceeds the size limit.".into()); }
        bytes.extend_from_slice(&chunk);
    }
    let value = serde_json::from_slice(&bytes).map_err(|_| "The endpoint returned a login page or invalid JSON. Check API access and the base URL.")?;
    parse_models(&value)
}

pub fn validate_profile(id: &str, config: &CustomOpenAIConfig) -> Result<(), String> {
    let expected = match id {
        "tamu-gateway" => "gateway.api.tamu.ai",
        "tamu-chat" => "chat-api.tamu.ai",
        _ => return Err("Unknown connection preset.".into()),
    };
    let url = reqwest::Url::parse(&config.endpoint).map_err(|_| "Enter a valid API base URL.")?;
    if url.scheme() != "https" || url.host_str() != Some(expected) || !url.username().is_empty()
        || url.password().is_some() || url.query().is_some() || url.fragment().is_some()
        || url.port().is_some() {
        return Err(format!("This preset requires an HTTPS endpoint on {expected}. Use Custom Server for another host."));
    }
    if config.model.trim().is_empty() || config.model.len() > 200 { return Err("Enter a model ID.".into()); }
    Ok(())
}

async fn init(pool: &sqlx::SqlitePool) -> Result<(), String> {
    sqlx::query("CREATE TABLE IF NOT EXISTS provider_connections (id TEXT PRIMARY KEY, config TEXT NOT NULL)")
        .execute(pool).await.map_err(|_| "Cannot initialize saved connections.".to_string())?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub config: CustomOpenAIConfig,
}

#[tauri::command]
pub async fn provider_connections(state: tauri::State<'_, AppState>) -> Result<Vec<Connection>, String> {
    let pool = state.db_manager.pool();
    init(pool).await?;
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT id,config FROM provider_connections ORDER BY id")
        .fetch_all(pool).await.map_err(|_| "Cannot load saved connections.")?;
    let mut connections = Vec::new();
    for (id, json) in rows {
        let mut config: CustomOpenAIConfig = serde_json::from_str(&json).map_err(|_| "Saved connection is damaged.")?;
        config.api_key = config.api_key.map(|key| crate::secrets::unprotect(&key)).transpose()?;
        connections.push(Connection { id, config });
    }
    // Offer the user's existing gateway without copying or changing it until explicitly saved.
    if !connections.iter().any(|c| c.id == "tamu-gateway") {
        if let Some(config) = SettingsRepository::get_custom_openai_config(pool).await.map_err(|_| "Cannot load current connection.")? {
            if validate_profile("tamu-gateway", &config).is_ok() { connections.push(Connection { id: "tamu-gateway".into(), config }); }
        }
    }
    Ok(connections)
}

#[tauri::command]
pub async fn save_provider_connection(state: tauri::State<'_, AppState>, id: String, config: CustomOpenAIConfig) -> Result<(), String> {
    validate_profile(&id, &config)?;
    let pool = state.db_manager.pool();
    init(pool).await?;
    let mut stored = config;
    stored.api_key = stored.api_key.filter(|key| !key.trim().is_empty()).map(|key| crate::secrets::protect(&key)).transpose()?;
    let json = serde_json::to_string(&stored).map_err(|_| "Cannot encode saved connection.")?;
    sqlx::query("INSERT INTO provider_connections(id,config) VALUES(?,?) ON CONFLICT(id) DO UPDATE SET config=excluded.config")
        .bind(id).bind(json).execute(pool).await.map_err(|_| "Cannot save connection.".to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "Uses explicitly supplied private profile and authenticated provider access; synthetic input only"]
    async fn live_saved_connections() {
        let app_data = std::path::PathBuf::from(std::env::var_os("MEETILY_SMOKE_APP_DATA").expect("Set MEETILY_SMOKE_APP_DATA to your own profile"));
        let options = sqlx::sqlite::SqliteConnectOptions::new().filename(app_data.join("meeting_minutes.sqlite")).read_only(true);
        let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
        let rows: Vec<(String, String)> = sqlx::query_as("SELECT id,config FROM provider_connections ORDER BY id").fetch_all(&pool).await.unwrap();
        for (id, json) in rows {
            let mut config: CustomOpenAIConfig = serde_json::from_str(&json).unwrap();
            config.api_key = config.api_key.map(|key| crate::secrets::unprotect(&key).unwrap());
            let models = list_connection_models(config.endpoint.clone(), config.api_key.clone(), Some(id.clone())).await.unwrap();
            let model = models.iter().find(|m| m.id == "gpt-4.1" || m.id == "protected.gpt-4.1").expect("GPT-4.1 is required for this explicit smoke test");
            let result = crate::summary::llm_client::generate_summary(&reqwest::Client::new(), &crate::summary::llm_client::LLMProvider::CustomOpenAI,
                &model.id, config.api_key.as_deref().unwrap_or(""), "This is a synthetic connection test. Never use tools.", "Reply exactly MEETILY_OK.",
                None, Some(&config.endpoint), Some(512), None, None, Some(&app_data), None).await.unwrap();
            assert_eq!(result.content.trim(), "MEETILY_OK");
            println!("{}: {} models and synthetic completion verified", id, models.len());
        }
        let models = crate::codex_provider::list_models(&app_data).await.unwrap();
        assert!(!models.is_empty());
        let result = crate::codex_provider::generate(&app_data, "default", "Summarize this synthetic meeting in one short sentence. Never use tools.", "Synthetic meeting: The team confirmed that the test connection is working.", None).await.unwrap();
        assert!(!result.trim().is_empty());
        println!("Codex: {} models and synthetic completion verified", models.len());
        pool.close().await;
    }
    #[test]
    fn discovery_preserves_api_paths_and_exact_model_ids() {
        assert_eq!(models_url("https://chat-api.tamu.ai/openai/").unwrap().as_str(), "https://chat-api.tamu.ai/openai/models");
        assert_eq!(models_url("https://gateway.api.tamu.ai/v1").unwrap().as_str(), "https://gateway.api.tamu.ai/v1/models");
        assert!(models_url("https://user:secret@example.invalid/v1").is_err());
        let models = parse_models(&serde_json::json!({"data":[{"id":"protected.gpt-4.1"},{"id":"protected.Claude Opus 4.1"},{"id":"protected.gpt-4.1"},{"id":"text-embedding-3-small"},{"id":"gpt-image-2"}]})).unwrap();
        assert_eq!(models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["protected.Claude Opus 4.1", "protected.gpt-4.1"]);
        assert!(parse_models(&serde_json::json!({"error":"secret provider response"})).unwrap_err().contains("model list"));
    }
    #[test]
    fn presets_never_send_credentials_to_other_hosts() {
        let mut c = CustomOpenAIConfig { endpoint: "https://gateway.api.tamu.ai/v1".into(), api_key: None, model: "example".into(), max_tokens: None, temperature: None, top_p: None };
        assert!(validate_profile("tamu-gateway", &c).is_ok());
        for endpoint in ["http://gateway.api.tamu.ai/v1", "https://gateway.api.tamu.ai.evil.invalid/v1", "https://user@gateway.api.tamu.ai/v1", "https://gateway.api.tamu.ai/v1?key=example", "https://chat-api.tamu.ai/openai"] {
            c.endpoint = endpoint.into(); assert!(validate_profile("tamu-gateway", &c).is_err());
        }
        c.endpoint = "https://chat-api.tamu.ai/openai".into();
        assert!(validate_profile("tamu-chat", &c).is_ok());
    }
}
