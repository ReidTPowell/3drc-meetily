//! Saved connection presets. Credentials never belong in source or release artifacts.
use crate::{database::repositories::setting::SettingsRepository, state::AppState, summary::CustomOpenAIConfig};
use serde::{Deserialize, Serialize};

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
