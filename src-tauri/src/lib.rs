// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
use serde_json::Value;
use std::{env, fs, fs::OpenOptions, io::Write, path::PathBuf, process::Command, time::{Duration, SystemTime, UNIX_EPOCH}};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_status,
            fetch_minecraft_manifest,
            search_modrinth_mods,
            install_modrinth_mod,
            detect_java,
            get_game_directory,
            get_profile_game_directory,
            list_profile_mods,
            set_profile_mod_enabled,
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
    if query.chars().count() > 200 {
        return Err("Search query must be 200 characters or fewer.".into());
    }
    if game_version.as_deref().is_some_and(|version| !version.is_empty() && !safe_version(version)) {
        return Err("Invalid Minecraft version filter.".into());
    }
    if loader.as_deref().is_some_and(|value| !value.is_empty() && !matches!(value, "fabric" | "quilt" | "forge" | "neoforge")) {
        return Err("Unsupported mod loader filter.".into());
    }

    let client = http_client()?;
    let mut facets = vec![vec!["project_type:mod".to_string()]];
    if let Some(loader) = loader.filter(|value| !value.is_empty()) {
        facets.push(vec![format!("categories:{loader}")]);
    }
    let facets = serde_json::to_string(&facets)
        .map_err(|e| format!("Could not encode Modrinth search filters: {e}"))?;
    let mut params = vec![("query".to_string(), query), ("limit".to_string(), "20".to_string()), ("facets".to_string(), facets)];
    if let Some(version) = game_version.filter(|value| !value.is_empty()) {
        let encoded = serde_json::to_string(&vec![version])
            .map_err(|e| format!("Could not encode Minecraft version filter: {e}"))?;
        params.push(("versions".into(), encoded));
    }
    let response = client.get("https://api.modrinth.com/v2/search").query(&params).send().await
        .map_err(|e| format!("Could not reach Modrinth: {e}"))?;
    if !response.status().is_success() { return Err(format!("Modrinth returned HTTP {}", response.status())); }
    response.json::<Value>().await.map_err(|e| format!("Invalid Modrinth response: {e}"))
}

#[tauri::command]
async fn install_modrinth_mod(project_id: String, game_version: String, loader: String, profile_id: Option<String>) -> Result<String, String> {
    if project_id.is_empty() || project_id.len() > 64 || !project_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Invalid Modrinth project identifier.".into());
    }
    if !safe_version(&game_version) || !matches!(loader.as_str(), "fabric" | "quilt" | "forge" | "neoforge") {
        return Err("Invalid game version or mod loader.".into());
    }

    let client = http_client()?;
    let response: Value = client.get(format!("https://api.modrinth.com/v2/project/{project_id}/version"))
        .query(&[("game_versions", serde_json::to_string(&vec![game_version.clone()]).map_err(|e| format!("Could not encode game version: {e}"))?), ("loaders", serde_json::to_string(&vec![loader.clone()]).map_err(|e| format!("Could not encode loader: {e}"))?)])
        .send().await.map_err(|e| format!("Could not reach Modrinth: {e}"))?
        .error_for_status().map_err(|e| format!("Modrinth version lookup failed: {e}"))?
        .json().await.map_err(|e| format!("Invalid Modrinth version response: {e}"))?;

    let versions = response.as_array().ok_or("Modrinth returned no compatible versions")?;
    let file = versions.iter().find_map(|v| v["files"].as_array()?.iter()
        .find(|f| f["primary"] == true).or_else(|| v["files"].as_array()?.first()));
    let file = file.ok_or("No downloadable file is available for this game version and loader")?;
    let filename = file["filename"].as_str().ok_or("Modrinth file has no filename")?;
    if !safe_mod_filename(filename) {
        return Err("Modrinth returned an unsafe or unsupported mod filename.".into());
    }
    let url = file["url"].as_str().ok_or("Modrinth file has no download URL")?;
    if !is_trusted_modrinth_download_url(url) {
        return Err("Modrinth returned an unexpected or unsafe download URL.".into());
    }
    let mut download = client.get(url).send().await.map_err(|e| format!("Mod download failed: {e}"))?
        .error_for_status().map_err(|e| format!("Mod download returned an error: {e}"))?;
    const MAX_MOD_BYTES: usize = 200 * 1024 * 1024;
    if download.content_length().is_some_and(|size| size > MAX_MOD_BYTES as u64) {
        return Err("Mod download exceeds the 200 MB safety limit.".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = download.chunk().await.map_err(|e| format!("Could not read mod download: {e}"))? {
        if bytes.len().saturating_add(chunk.len()) > MAX_MOD_BYTES {
            return Err("Mod download exceeds the 200 MB safety limit.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err("Downloaded mod file is empty.".into());
    }
    let expected = file["hashes"]["sha512"].as_str()
        .ok_or("Modrinth did not provide a SHA-512 hash; refusing an unverifiable download")?;
    use sha2::{Digest, Sha512};
    let actual = format!("{:x}", Sha512::digest(&bytes));
    if !actual.eq_ignore_ascii_case(expected) {
        return Err("Downloaded mod failed its SHA-512 integrity check; the file was not installed.".into());
    }

    let game_dir = match profile_id.as_deref() {
        Some(id) => profile_game_directory(id)?,
        None => PathBuf::from(get_game_directory()?),
    };
    let mods_dir = game_dir.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|e| format!("Could not create mods directory: {e}"))?;
    let destination = mods_dir.join(filename);
    if destination.exists() {
        return Err(format!("{filename} is already installed."));
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temp = mods_dir.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
    let mut temp_file = OpenOptions::new().write(true).create_new(true).open(&temp)
        .map_err(|e| format!("Could not create a unique temporary mod file: {e}"))?;
    if let Err(error) = temp_file.write_all(&bytes) {
        drop(temp_file);
        let _ = fs::remove_file(&temp);
        return Err(format!("Could not write temporary mod file: {error}"));
    }
    drop(temp_file);
    fs::rename(&temp, &destination).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("Could not finish installing mod: {e}")
    })?;
    Ok(format!("Installed {filename} to {}", mods_dir.display()))
}

fn profile_mod_settings_directory(profile_id: &str) -> Result<PathBuf, String> {
    if !safe_profile_id(profile_id) {
        return Err("Invalid profile identifier.".into());
    }
    let base = env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Roaming")))
        .ok_or("Could not locate the Windows application data directory")?;
    let directory = base.join("HyPeR Client").join("profiles").join(profile_id).join("mod-state");
    fs::create_dir_all(&directory)
        .map_err(|e| format!("Could not create profile mod settings directory: {e}"))?;
    Ok(directory)
}

#[tauri::command]
fn list_profile_mods(profile_id: String) -> Result<Value, String> {
    let game_dir = profile_game_directory(&profile_id)?;
    let mods_dir = game_dir.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|e| format!("Could not open shared mods directory: {e}"))?;
    let settings_dir = profile_mod_settings_directory(&profile_id)?;
    let entries = fs::read_dir(&mods_dir).map_err(|e| format!("Could not list shared mods: {e}"))?;
    let mut mods = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|e| format!("Could not read a mod entry: {e}"))?;
        let file_type = entry.file_type().map_err(|e| format!("Could not inspect a mod entry: {e}"))?;
        if !file_type.is_file() {
            continue;
        }
        let Some(filename) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !safe_mod_filename(&filename) {
            continue;
        }
        let marker = settings_dir.join(format!("{filename}.disabled"));
        let enabled = match fs::symlink_metadata(&marker) {
            Ok(metadata) => !metadata.file_type().is_file(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => return Err(format!("Could not read saved mod selection: {error}")),
        };
        mods.push(serde_json::json!({ "filename": filename, "enabled": enabled }));
    }

    mods.sort_by(|left, right| {
        left["filename"].as_str().unwrap_or("").to_ascii_lowercase()
            .cmp(&right["filename"].as_str().unwrap_or("").to_ascii_lowercase())
    });
    Ok(Value::Array(mods))
}

#[tauri::command]
fn set_profile_mod_enabled(profile_id: String, filename: String, enabled: bool) -> Result<String, String> {
    if !safe_mod_filename(&filename) {
        return Err("Invalid mod filename.".into());
    }
    let game_dir = profile_game_directory(&profile_id)?;
    let mods_dir = game_dir.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|e| format!("Could not open shared mods directory: {e}"))?;
    let mod_path = mods_dir.join(&filename);
    let metadata = fs::symlink_metadata(&mod_path)
        .map_err(|_| format!("The shared mod file {filename} was not found."))?;
    if !metadata.file_type().is_file() {
        return Err("The selected mod entry is not a regular file.".into());
    }

    // Profile selection is metadata only: never rename, move, or delete shared JARs.
    let settings_dir = profile_mod_settings_directory(&profile_id)?;
    let marker = settings_dir.join(format!("{filename}.disabled"));
    if enabled {
        match fs::remove_file(&marker) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Could not enable this mod for the profile: {error}")),
        }
    } else {
        match OpenOptions::new().write(true).create_new(true).open(&marker) {
            Ok(_file) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("Could not save this profile's mod selection: {error}")),
        }
    }

    Ok(format!("{} {filename} in this profile's saved mod selection. The shared JAR was not changed.", if enabled { "Enabled" } else { "Disabled" }))
}

#[tauri::command]
fn detect_java() -> Result<Value, String> {
    let java_path = java_executable();
    let output = Command::new(&java_path).arg("-version").output()
        .map_err(|_| "Java was not found. Set JAVA_HOME or add the Java bin directory to PATH.".to_string())?;
    if !output.status.success() { return Err("Java is installed but could not be executed.".into()); }
    let text = String::from_utf8_lossy(&output.stderr).to_string()
        + &String::from_utf8_lossy(&output.stdout);
    let version = text.lines().find(|line| line.contains("version"))
        .unwrap_or("Java detected").trim().to_string();
    let major = parse_java_major(&text).ok_or("Java was found, but its version could not be determined.")?;
    Ok(serde_json::json!({
        "available": true,
        "version": version,
        "major": major,
        "path": java_path.to_string_lossy()
    }))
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

fn profile_game_directory(profile_id: &str) -> Result<PathBuf, String> {
    if !safe_profile_id(profile_id) {
        return Err("Invalid profile identifier.".into());
    }
    // Profiles intentionally share the standard Minecraft game directory.
    // Profile-specific preferences (version, memory, and selected mods) are
    // stored separately by the launcher; game assets and installed files are shared.
    PathBuf::from(get_game_directory()?).canonicalize()
        .map_err(|e| format!("Could not resolve the shared Minecraft game directory: {e}"))
}

#[tauri::command]
fn get_profile_game_directory(profile_id: String) -> Result<String, String> {
    Ok(profile_game_directory(&profile_id)?.to_string_lossy().to_string())
}

#[tauri::command]
async fn install_fabric(game_version: String, loader_version: Option<String>, profile_id: Option<String>) -> Result<String, String> {
    if !safe_version(&game_version) { return Err("Invalid Minecraft version identifier.".into()); }
    let java_path = java_executable();
    let java = Command::new(&java_path).arg("-version").output()
        .map_err(|_| "Java is required. Set JAVA_HOME or add a compatible Java runtime to PATH.".to_string())?;
    if !java.status.success() { return Err("Java could not be started.".into()); }
    let java_text = String::from_utf8_lossy(&java.stderr).to_string()
        + &String::from_utf8_lossy(&java.stdout);
    let java_major = parse_java_major(&java_text)
        .ok_or("Java was found, but its version could not be determined.")?;
    let required_java = required_java_major(&game_version);
    if java_major < required_java {
        return Err(format!(
            "Minecraft {game_version} requires Java {required_java} or newer, but Java {java_major} is currently selected on PATH."
        ));
    }

    let game_dir = match profile_id.as_deref() {
        Some(id) => profile_game_directory(id)?,
        None => PathBuf::from(get_game_directory()?),
    };
    let client = http_client()?;
    let loader = match loader_version {
        Some(v) if safe_version(&v) => v,
        Some(_) => return Err("Invalid Fabric Loader version.".into()),
        None => {
            let versions: Value = client.get(format!("https://meta.fabricmc.net/v2/versions/loader/{game_version}"))
                .send().await.map_err(|e| format!("Could not reach Fabric metadata: {e}"))?
                .error_for_status().map_err(|e| format!("Fabric metadata request failed: {e}"))?
                .json().await.map_err(|e| format!("Invalid Fabric metadata: {e}"))?;
            versions.as_array().and_then(|a| a.iter().find(|v| v["loader"]["stable"] == true))
                .and_then(|v| v["loader"]["version"].as_str()).filter(|v| safe_version(v))
                .ok_or("Fabric returned no valid stable Loader version for this Minecraft release")?.to_string()
        }
    };
    if !safe_version(&loader) {
        return Err("Fabric returned an invalid Loader version.".into());
    }
    let installer_versions: Value = client.get("https://meta.fabricmc.net/v2/versions/installer")
        .send().await.map_err(|e| format!("Could not reach Fabric installer metadata: {e}"))?
        .error_for_status().map_err(|e| format!("Fabric installer metadata failed: {e}"))?
        .json().await.map_err(|e| format!("Invalid Fabric installer metadata: {e}"))?;
    let installer = installer_versions.as_array()
        .and_then(|versions| versions.iter().find(|version| version["stable"] == true))
        .and_then(|version| version["version"].as_str())
        .filter(|version| safe_version(version))
        .ok_or("Fabric did not publish a valid stable installer version")?;
    let url = format!("https://maven.fabricmc.net/net/fabricmc/fabric-installer/{installer}/fabric-installer-{installer}.jar");
    let mut response = client.get(url).send().await
        .map_err(|e| format!("Could not download Fabric installer: {e}"))?
        .error_for_status().map_err(|e| format!("Fabric installer download failed: {e}"))?;
    const MAX_FABRIC_INSTALLER_BYTES: usize = 30 * 1024 * 1024;
    if response.content_length().is_some_and(|size| size > MAX_FABRIC_INSTALLER_BYTES as u64) {
        return Err("Fabric installer exceeds the 30 MB safety limit.".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| format!("Could not read Fabric installer: {e}"))? {
        if bytes.len().saturating_add(chunk.len()) > MAX_FABRIC_INSTALLER_BYTES {
            return Err("Fabric installer exceeds the 30 MB safety limit.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() || !bytes.starts_with(b"PK\x03\x04") {
        return Err("Fabric installer download is invalid or empty.".into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let installer_path = env::temp_dir().join(format!("hyper-fabric-installer-{}-{nonce}-{installer}.jar", std::process::id()));
    let mut installer_file = OpenOptions::new().write(true).create_new(true).open(&installer_path)
        .map_err(|e| format!("Could not create a unique Fabric installer file: {e}"))?;
    if let Err(error) = installer_file.write_all(&bytes) {
        drop(installer_file);
        let _ = fs::remove_file(&installer_path);
        return Err(format!("Could not save Fabric installer: {error}"));
    }
    drop(installer_file);
    let launch_result = Command::new(&java_path)
        .arg("-jar").arg(&installer_path).arg("client")
        .arg("-dir").arg(&game_dir)
        .arg("-mcversion").arg(&game_version)
        .arg("-loader").arg(&loader)
        .arg("-noprofile")
        .output();
    let _ = fs::remove_file(&installer_path);
    let output = launch_result.map_err(|e| format!("Could not start Fabric installer: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if !stderr.trim().is_empty() { stderr.trim() } else { stdout.trim() };
        let detail: String = detail.chars().take(500).collect();
        return Err(if detail.is_empty() {
            "Fabric installation failed: the installer exited unsuccessfully without diagnostic output.".into()
        } else {
            format!("Fabric installation failed: {detail}")
        });
    }
    Ok(format!("Fabric Loader {loader} installed for Minecraft {game_version} in {}", game_dir.display()))
}

fn java_executable() -> PathBuf {
    let executable = if cfg!(windows) { "java.exe" } else { "java" };
    for variable in ["JAVA_HOME", "JDK_HOME"] {
        if let Some(home) = env::var_os(variable) {
            let candidate = PathBuf::from(home).join("bin").join(executable);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    PathBuf::from(executable)
}

fn parse_java_major(output: &str) -> Option<u32> {
    let version = output.lines()
        .find(|line| line.contains("version"))?
        .split('"').nth(1)?;
    let mut parts = version.split(|character| matches!(character, '.' | '-' | '+'));
    let first = parts.next()?.parse::<u32>().ok()?;
    if first == 1 {
        parts.next()?.parse::<u32>().ok()
    } else {
        Some(first)
    }
}

fn required_java_major(minecraft_version: &str) -> u32 {
    let mut parts = minecraft_version.split('.');
    let Some("1") = parts.next() else { return 21 };
    let Some(minor) = parts.next().and_then(|part| part.parse::<u32>().ok()) else { return 21 };
    let patch = parts.next().and_then(|part| part.split('-').next())
        .and_then(|part| part.parse::<u32>().ok()).unwrap_or(0);

    if minor > 20 || (minor == 20 && patch >= 5) {
        21
    } else if minor >= 18 {
        17
    } else if minor == 17 {
        16
    } else {
        8
    }
}

fn safe_profile_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 48
        && value.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphanumeric())
        && value.chars().all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
}

fn safe_version(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 40
        && value.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphanumeric())
        && value.as_bytes().last().is_some_and(|byte| byte.is_ascii_alphanumeric())
        && !value.contains("..")
        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

fn safe_mod_filename(filename: &str) -> bool {
    if filename.is_empty()
        || filename.len() > 180
        || !filename.to_ascii_lowercase().ends_with(".jar")
        || filename.ends_with('.')
        || filename.ends_with(' ')
        || filename.chars().any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
    {
        return false;
    }

    let stem = filename.split('.').next().unwrap_or("").trim_end_matches(|c| c == ' ' || c == '.').to_ascii_uppercase();
    !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !(stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
}

fn is_trusted_modrinth_download_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some("cdn.modrinth.com")
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("HyPeR-Client/0.2.0 (Minecraft launcher)")
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 5 {
                return attempt.stop();
            }
            let same_https_origin = attempt.previous().last().is_some_and(|previous| {
                previous.scheme() == "https"
                    && attempt.url().scheme() == "https"
                    && previous.host_str() == attempt.url().host_str()
                    && previous.port_or_known_default() == attempt.url().port_or_known_default()
            });
            if same_https_origin {
                attempt.follow()
            } else {
                attempt.error("cross-origin or non-HTTPS redirect blocked")
            }
        }))
        .build().map_err(|e| format!("Could not initialize network client: {e}"))
}


#[cfg(test)]
mod tests {
    use super::{is_trusted_modrinth_download_url, parse_java_major, required_java_major, safe_mod_filename, safe_profile_id, safe_version};

    #[test]
    fn accepts_only_the_exact_modrinth_https_download_origin() {
        assert!(is_trusted_modrinth_download_url("https://cdn.modrinth.com/data/example.jar"));
        assert!(!is_trusted_modrinth_download_url("http://cdn.modrinth.com/data/example.jar"));
        assert!(!is_trusted_modrinth_download_url("https://cdn.modrinth.com.evil.example/data/example.jar"));
        assert!(!is_trusted_modrinth_download_url("https://evil.example/cdn.modrinth.com/data/example.jar"));
        assert!(!is_trusted_modrinth_download_url("https://cdn.modrinth.com:8443/data/example.jar"));
        assert!(!is_trusted_modrinth_download_url("https://user@cdn.modrinth.com/data/example.jar"));
    }

    #[test]
    fn parses_modern_and_legacy_java_version_strings() {
        assert_eq!(parse_java_major("openjdk version \"21.0.1\" 2024-10-15"), Some(21));
        assert_eq!(parse_java_major("java version \"17.0.9\" 2023-10-17"), Some(17));
        assert_eq!(parse_java_major("java version \"1.8.0_402\""), Some(8));
        assert_eq!(parse_java_major("not a java version"), None);
    }

    #[test]
    fn selects_the_minimum_java_major_for_minecraft_versions() {
        assert_eq!(required_java_major("1.21.4"), 21);
        assert_eq!(required_java_major("1.20.5"), 21);
        assert_eq!(required_java_major("1.20.4"), 17);
        assert_eq!(required_java_major("1.18.2"), 17);
        assert_eq!(required_java_major("1.17.1"), 16);
        assert_eq!(required_java_major("1.16.5"), 8);
    }

    #[test]
    fn accepts_safe_profile_identifiers() {
        for value in ["default", "pvp", "survival", "custom-k8x2", "profile_01"] {
            assert!(safe_profile_id(value), "expected {value:?} to be accepted");
        }
    }

    #[test]
    fn rejects_unsafe_profile_identifiers() {
        for value in ["", "../outside", "profile/name", "profile\\\\name", "two words", ".hidden"] {
            assert!(!safe_profile_id(value), "expected {value:?} to be rejected");
        }
        assert!(!safe_profile_id(&"x".repeat(49)));
    }

    #[test]
    fn accepts_supported_minecraft_and_loader_identifiers() {
        for value in ["1.21.4", "1.20.1", "1.21.4-0.16.10", "0.16.10", "snapshot_24w14a"] {
            assert!(safe_version(value), "expected {value:?} to be accepted");
        }
    }

    #[test]
    fn rejects_empty_oversized_or_malformed_identifiers() {
        assert!(!safe_version(""));
        assert!(!safe_version(&"1".repeat(41)));
        assert!(!safe_version("--option"));
        assert!(!safe_version(".."));
        assert!(!safe_version("1..21"));
        assert!(!safe_version("1.21.4-"));
    }

    #[test]
    fn rejects_path_separators_and_argument_injection_characters() {
        for value in ["../1.21.4", "1.21.4/../../mods", "1.21.4\\\\evil", "1.21.4 --help", "1.21.4;whoami", "1.21.4\\n"] {
            assert!(!safe_version(value), "expected {value:?} to be rejected");
        }
    }

    #[test]
    fn accepts_safe_jar_filenames() {
        for filename in ["Sodium-fabric-1.21.4.jar", "mod with spaces.jar", "mod_中文.jar"] {
            assert!(safe_mod_filename(filename), "expected {filename:?} to be accepted");
        }
    }

    #[test]
    fn rejects_unsafe_or_non_jar_filenames() {
        for filename in ["", "../evil.jar", "folder\\evil.jar", "run.exe", "CON.jar", "LPT1.jar", "bad:name.jar", "trailing.jar ", "bad*.jar"] {
            assert!(!safe_mod_filename(filename), "expected {filename:?} to be rejected");
        }
    }
}
