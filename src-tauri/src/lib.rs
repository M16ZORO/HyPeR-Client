use serde_json::Value;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_status, fetch_minecraft_manifest])
        .run(tauri::generate_context!())
        .expect("error while running HyPeR Client");
}

#[tauri::command]
fn app_status() -> &'static str {
    "HyPeR Client desktop shell is running. Minecraft metadata service is available."
}

/// Retrieves Mojang's official version manifest. This is metadata only; no game files
/// are installed or executed by this command.
#[tauri::command]
async fn fetch_minecraft_manifest() -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("HyPeR-Client/0.1.0")
        .build()
        .map_err(|e| format!("Could not initialize network client: {e}"))?;

    let response = client
        .get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
        .send()
        .await
        .map_err(|e| format!("Could not reach Mojang metadata service: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("Mojang metadata service returned HTTP {}", response.status()));
    }

    response
        .json::<Value>()
        .await
        .map_err(|e| format!("Mojang returned invalid version metadata: {e}"))
}
