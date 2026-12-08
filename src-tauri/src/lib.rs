use serde_json::Value;
use std::{env, fs, path::{Path, PathBuf}, process::Command};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_status,
            fetch_minecraft_manifest,
            search_modrinth_mods,
            detect_java,
            get_game_directory,
            install_fabric
        ])
        .run(tauri::generate_context!())
        .expect("error while running HyPeR Client");
}

#[tauri::command]
fn app_status() -> &'static str {
    "HyPeR Client desktop shell is running."
}

#[tauri::command]
async fn fetch_minecraft_manifest() -> Result<Value, String> {
    let client = http_client()?;
    let response = client.get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
        .send().await.map_err(|e| format!("Could not reach Mojang: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("Mojang returned HTTP {}", response.status()));
    }
    response.json::<Value>().await.map_err(|e| format!("Invalid Mojang manifest: {e}"))
}

#[tauri::command]
async fn search_modrinth_mods(query: String, game_version: Option<String>, loader: Option<String>) -> Result<Value, String> {
    let client = http_client()?;
    let facets = match loader.filter(|v| !v.is_empty()) {
        Some(loader) => serde_json::to_string(&vec![vec!["project_type:mod".to_string()], vec![format!("categories:{loader}")]]).unwrap(),
        None => r#"[["project_type:mod"]]"#.to_string(),
    };
    let mut params = vec![("query".to_string(), query), ("limit".to_string(), "20".to_string()), ("facets".to_string(), facets)];
    if let Some(version) = game_version.filter(|v| !v.is_empty()) {
        params.push(("versions".into(), serde_json::to_string(&vec![version]).unwrap()));
    }
    let response = client.get("https://api.modrinth.com/v2/search").query(&params).send().await
        .map_err(|e| format!("Could not reach Modrinth: {e}"))?;
    if !response.status().is_success() { return Err(format!("Modrinth returned HTTP {}", response.status())); }
    response.json::<Value>().await.map_err(|e| format!("Invalid Modrinth response: {e}"))
}

#[tauri::command]
fn detect_java() -> Result<Value, String> {
    let output = Command::new("java").arg("-version").output()
        .map_err(|_| "Java was not found on PATH. Install a Java runtime or configure a runtime path.".to_string())?;
    if !output.status.success() { return Err("Java is installed but could not be executed.".into()); }
    let text = String::from_utf8_lossy(&output.stderr).to_string()
        + &String::from_utf8_lossy(&output.stdout);
    let version = text.lines().next().unwrap_or("Java detected").trim().to_string();
    Ok(serde_json::json!({ "available": true, "version": version }))
}

#[tauri::command]
fn get_game_directory() -> Result<String, String> {
    let base = env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Roaming")))
        .ok_or("Could not locate the Windows application data directory")?;
    let path = base.join(".minecraft");
    fs::create_dir_all(&path).map_err(|e| format!("Could not create game directory: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
async fn install_fabric(game_version: String, loader_version: Option<String>) -> Result<String, String> {
    if !safe_version(&game_version) { return Err("Invalid Minecraft version identifier.".into()); }
    let java = Command::new("java").arg("-version").output()
        .map_err(|_| "Java is required. Install a compatible Java runtime first.".to_string())?;
    if !java.status.success() { return Err("Java could not be started.".into()); }

    let game_dir = PathBuf::from(get_game_directory()?);
    let client = http_client()?;
    let loader = match loader_version {
        Some(v) if safe_version(&v) => v,
        Some(_) => return Err("Invalid Fabric Loader version.".into()),
        None => {
            let versions: Value = client.get("https://meta.fabricmc.net/v2/versions/loader")
                .send().await.map_err(|e| format!("Could not reach Fabric metadata: {e}"))?
                .error_for_status().map_err(|e| format!("Fabric metadata request failed: {e}"))?
                .json().await.map_err(|e| format!("Invalid Fabric metadata: {e}"))?;
            versions.as_array().and_then(|a| a.iter().find(|v| v["loader"]["stable"] == true))
                .and_then(|v| v["loader"]["version"].as_str()).ok_or("No stable Fabric Loader version was returned")?.to_string()
        }
    };
    let installer_versions: Value = client.get("https://meta.fabricmc.net/v2/versions/installer")
        .send().await.map_err(|e| format!("Could not reach Fabric installer metadata: {e}"))?
        .error_for_status().map_err(|e| format!("Fabric installer metadata failed: {e}"))?
        .json().await.map_err(|e| format!("Invalid Fabric installer metadata: {e}"))?;
    let installer = installer_versions.as_array().and_then(|a| a.first())
        .and_then(|v| v["version"].as_str()).ok_or("Fabric did not publish an installer version")?;
    let url = format!("https://maven.fabricmc.net/net/fabricmc/fabric-installer/{installer}/fabric-installer-{installer}.jar");
    let bytes = client.get(url).send().await.map_err(|e| format!("Could not download Fabric installer: {e}"))?
        .error_for_status().map_err(|e| format!("Fabric installer download failed: {e}"))?
        .bytes().await.map_err(|e| format!("Could not read Fabric installer: {e}"))?;
    let installer_path = env::temp_dir().join(format!("hyper-fabric-installer-{installer}.jar"));
    fs::write(&installer_path, &bytes).map_err(|e| format!("Could not save Fabric installer: {e}"))?;
    let output = Command::new("java")
        .arg("-jar").arg(&installer_path).arg("client")
        .arg("-dir").arg(&game_dir)
        .arg("-mcversion").arg(&game_version)
        .arg("-loader").arg(&loader)
        .arg("-noprofile")
        .output().map_err(|e| format!("Could not start Fabric installer: {e}"))?;
    let _ = fs::remove_file(&installer_path);
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Fabric installation failed: {}", detail.lines().last().unwrap_or("installer exited unsuccessfully")));
    }
    Ok(format!("Fabric Loader {loader} installed for Minecraft {game_version} in {}", game_dir.display()))
}

fn safe_version(value: &str) -> bool {
    !value.is_empty() && value.len() <= 40 && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().user_agent("HyPeR-Client/0.2.0 (Minecraft launcher)")
        .build().map_err(|e| format!("Could not initialize network client: {e}"))
}
