// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
use serde_json::Value;
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::{env, fs, fs::OpenOptions, io::Write, path::PathBuf, process::Command, time::{Duration, SystemTime, UNIX_EPOCH}};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_status,
            fetch_minecraft_manifest,
            fetch_minecraft_version_details,
            resolve_minecraft_libraries,
            download_minecraft_libraries,
            download_minecraft_assets,
            extract_minecraft_natives,
            ensure_java_runtime,
            prepare_minecraft_version,
            download_minecraft_logging_config,
            build_launch_plan,
            install_vanilla_client,
            search_modrinth_mods,
            install_modrinth_mod,
            detect_java,
            get_game_directory,
            get_profile_game_directory,
            list_profile_mods,
            set_profile_mod_enabled,
            list_servers,
            save_server,
            delete_server,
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
    read_json_limited(response, 16 * 1024 * 1024, "Mojang version manifest").await
}

#[tauri::command]
async fn fetch_minecraft_version_details(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }

    let client = http_client()?;
    let manifest_response = client
        .get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
        .send()
        .await
        .map_err(|error| format!("Could not reach Mojang: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Mojang version manifest request failed: {error}"))?;
    let manifest = read_json_limited(manifest_response, 16 * 1024 * 1024, "Mojang version manifest").await?;
    let versions = manifest["versions"].as_array()
        .ok_or("Mojang version manifest does not contain a version list.")?;
    let entry = versions.iter().find(|entry| entry["id"].as_str() == Some(version_id.as_str()))
        .ok_or_else(|| format!("Minecraft version {version_id} is not present in the official Mojang manifest."))?;

    let metadata_url = entry["url"].as_str()
        .ok_or("Mojang version entry does not contain a metadata URL.")?;
    if !is_trusted_mojang_metadata_url(metadata_url) {
        return Err("Mojang returned an unexpected or unsafe version metadata URL.".into());
    }

    let metadata_response = client.get(metadata_url).send().await
        .map_err(|error| format!("Could not download Minecraft version metadata: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Minecraft version metadata request failed: {error}"))?;
    let metadata = read_json_limited(metadata_response, 8 * 1024 * 1024, "Minecraft version metadata").await?;

    if metadata["id"].as_str() != Some(version_id.as_str()) {
        return Err("Minecraft metadata identifier does not match the requested version.".into());
    }
    let client_download = &metadata["downloads"]["client"];
    let client_url = client_download["url"].as_str()
        .ok_or("Minecraft version metadata has no client download URL.")?;
    let client_sha1 = client_download["sha1"].as_str()
        .ok_or("Minecraft version metadata has no client SHA-1 checksum.")?;
    let client_size = client_download["size"].as_u64()
        .ok_or("Minecraft version metadata has no valid client download size.")?;
    if !is_trusted_mojang_game_download_url(client_url) || !is_sha1(client_sha1) || client_size == 0 {
        return Err("Minecraft client download metadata failed URL, checksum, or size validation.".into());
    }
    if metadata["libraries"].as_array().is_none() {
        return Err("Minecraft version metadata does not contain a valid library list.".into());
    }
    if metadata["assetIndex"]["id"].as_str().is_none()
        || metadata["assetIndex"]["url"].as_str().is_none()
        || !metadata["assetIndex"]["url"].as_str().is_some_and(is_trusted_mojang_metadata_url)
    {
        return Err("Minecraft asset-index metadata is missing or unsafe.".into());
    }

    Ok(metadata)
}

#[tauri::command]
async fn resolve_minecraft_libraries(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    let metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let platform = current_platform()?;
    let entries = metadata["libraries"].as_array()
        .ok_or("Minecraft metadata has no library list.")?;
    let mut resolved = Vec::new();
    let mut skipped = 0usize;

    for library in entries {
        if !minecraft_library_allowed(library, &platform)? {
            skipped += 1;
            continue;
        }
        let name = library["name"].as_str().ok_or("A library has no Maven coordinate.")?;
        let artifact = &library["downloads"]["artifact"];
        if artifact.is_object() {
            let path = artifact["path"].as_str().ok_or("A library artifact has no path.")?;
            let url = artifact["url"].as_str().ok_or("A library artifact has no URL.")?;
            validate_library_path(path)?;
            if !is_trusted_minecraft_library_url(url) {
                return Err(format!("Library {name} uses an unapproved download origin."));
            }
            resolved.push(serde_json::json!({
                "name": name, "path": path, "url": url,
                "sha1": artifact["sha1"], "size": artifact["size"], "native": false
            }));
        } else if let Some((path, url)) = legacy_library_artifact(library, name)? {
            resolved.push(serde_json::json!({
                "name": name, "path": path, "url": url,
                "sha1": Value::Null, "size": Value::Null, "native": false
            }));
        }

        if let Some(classifier) = selected_native_classifier(library, &platform)? {
            let native = &library["downloads"]["classifiers"][&classifier];
            let path = native["path"].as_str()
                .ok_or_else(|| format!("Native library {name} is missing its path."))?;
            let url = native["url"].as_str()
                .ok_or_else(|| format!("Native library {name} is missing its URL."))?;
            validate_library_path(path)?;
            if !is_trusted_minecraft_library_url(url) {
                return Err(format!("Native library {name} uses an unapproved download origin."));
            }
            resolved.push(serde_json::json!({
                "name": name, "path": path, "url": url,
                "sha1": native["sha1"], "size": native["size"],
                "native": true, "classifier": classifier,
                "extract_excludes": library["extract"]["exclude"]
            }));
        }
    }

    let mut deduplicated = Vec::new();
    let mut artifacts_by_path = std::collections::HashMap::<String, Value>::new();
    for artifact in resolved {
        let path = artifact["path"].as_str().ok_or("Resolved library artifact has no path.")?.to_string();
        if let Some(previous) = artifacts_by_path.get(&path) {
            if previous["url"] != artifact["url"]
                || previous["sha1"] != artifact["sha1"]
                || previous["size"] != artifact["size"]
                || previous["native"] != artifact["native"]
                || previous["extract_excludes"] != artifact["extract_excludes"]
            {
                return Err(format!("Minecraft metadata contains conflicting library artifacts for {path}."));
            }
            continue;
        }
        artifacts_by_path.insert(path, artifact.clone());
        deduplicated.push(artifact);
    }
    let resolved = deduplicated;

    Ok(serde_json::json!({
        "version": version_id,
        "platform": platform,
        "library_count": resolved.len(),
        "skipped_library_count": skipped,
        "libraries": resolved
    }))
}


#[tauri::command]
async fn download_minecraft_libraries(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }

    let resolved = resolve_minecraft_libraries(version_id.clone()).await?;
    let artifacts = resolved["libraries"].as_array()
        .ok_or("Resolved Minecraft library list is invalid.")?;
    if artifacts.len() > 2000 {
        return Err("Minecraft metadata contains too many library artifacts.".into());
    }

    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let libraries_root = game_dir.join("libraries");
    ensure_real_directory(&libraries_root)?;
    let client = http_client()?;
    let mut installed = 0usize;
    let mut already_valid = 0usize;
    let mut legacy_unverified = 0usize;
    let mut already_present_unverified = 0usize;
    let mut total_expected_size = 0u64;
    let mut total_downloaded = 0u64;
    let mut seen = std::collections::HashMap::<String, (String, String, Option<u64>)>::new();

    for artifact in artifacts {
        let relative = artifact["path"].as_str()
            .ok_or("A resolved library artifact has no destination path.")?;
        validate_library_path(relative)?;
        let url = artifact["url"].as_str()
            .ok_or("A resolved library artifact has no download URL.")?;
        if !is_trusted_minecraft_library_url(url) {
            return Err("A resolved library uses an unapproved download origin.".into());
        }
        let expected_sha1 = artifact["sha1"].as_str();
        if let Some(hash) = expected_sha1 {
            if !is_sha1(hash) {
                return Err(format!("Library {} has invalid SHA-1 metadata.", artifact["name"].as_str().unwrap_or("unknown")));
            }
        }
        let expected_size = artifact["size"].as_u64();
        if artifact["size"].is_number() && expected_size.is_none() {
            return Err("A library artifact has an invalid declared size.".into());
        }
        if expected_size == Some(0) || expected_size.is_some_and(|size| size > 256 * 1024 * 1024) {
            return Err("A library artifact has an invalid or excessive declared size.".into());
        }

        if let Some((previous_url, previous_hash, previous_size)) = seen.get(relative) {
            let hash = expected_sha1.unwrap_or("");
            if previous_url != url || previous_hash != hash || *previous_size != expected_size {
                return Err(format!("Minecraft metadata contains conflicting artifacts for {relative}."));
            }
            continue;
        }
        seen.insert(relative.to_string(), (url.to_string(), expected_sha1.unwrap_or("").to_string(), expected_size));
        if expected_sha1.is_none() {
            legacy_unverified += 1;
        }
        if let Some(size) = expected_size {
            total_expected_size = total_expected_size.checked_add(size)
                .ok_or("Minecraft library size total overflowed.")?;
            if total_expected_size > 4 * 1024 * 1024 * 1024 {
                return Err("Minecraft library set exceeds the 4 GB installation safety limit.".into());
            }
        }

        let mut destination = libraries_root.clone();
        let components: Vec<&str> = relative.split('/').collect();
        for component in &components[..components.len() - 1] {
            destination.push(component);
            ensure_real_directory(&destination)?;
        }
        destination.push(components[components.len() - 1]);

        match fs::symlink_metadata(&destination) {
            Ok(metadata) if metadata.file_type().is_file() => {
                if metadata.len() > 256 * 1024 * 1024 {
                    return Err(format!("Existing library {} exceeds the 256 MB safety limit; it was preserved.", destination.display()));
                }
                let bytes = fs::read(&destination)
                    .map_err(|error| format!("Could not verify existing library {}: {error}", destination.display()))?;
                let size_matches = expected_size.is_none_or(|size| size == bytes.len() as u64);
                if let Some(hash) = expected_sha1 {
                    if size_matches && sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
                        already_valid += 1;
                        continue;
                    }
                    return Err(format!("Existing library {} failed integrity verification. It was preserved; no file was overwritten.", destination.display()));
                }
                if size_matches {
                    already_present_unverified += 1;
                    continue;
                }
                return Err(format!("Existing legacy library {} has a size mismatch. It was preserved; no file was overwritten.", destination.display()));
            }
            Ok(_) => return Err(format!("Library destination {} is not a regular file; it was preserved.", destination.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Could not inspect library destination: {error}")),
        }

        let mut response = client.get(url).send().await
            .map_err(|error| format!("Could not download library {relative}: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Library download failed for {relative}: {error}"))?;
        if !is_trusted_minecraft_library_url(response.url().as_str()) {
            return Err(format!("Library {relative} redirected to an unapproved download origin."));
        }
        const MAX_LIBRARY_BYTES: usize = 256 * 1024 * 1024;
        if response.content_length().is_some_and(|size| size > MAX_LIBRARY_BYTES as u64) {
            return Err(format!("Library {relative} exceeds the 256 MB safety limit."));
        }
        if let (Some(expected), Some(actual)) = (expected_size, response.content_length()) {
            if expected != actual {
                return Err(format!("Library {relative} response size does not match Mojang metadata."));
            }
        }

        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await
            .map_err(|error| format!("Could not read library {relative}: {error}"))?
        {
            if bytes.len().saturating_add(chunk.len()) > MAX_LIBRARY_BYTES
                || expected_size.is_some_and(|size| bytes.len().saturating_add(chunk.len()) as u64 > size)
            {
                return Err(format!("Library {relative} exceeded its declared or maximum download size."));
            }
            bytes.extend_from_slice(&chunk);
        }
        if bytes.is_empty() || expected_size.is_some_and(|size| size != bytes.len() as u64) {
            return Err(format!("Library {relative} download was empty or incomplete."));
        }
        if let Some(hash) = expected_sha1 {
            if !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
                return Err(format!("Library {relative} failed its SHA-1 integrity check; it was not installed."));
            }
        }
        total_downloaded = total_downloaded.checked_add(bytes.len() as u64)
            .ok_or("Downloaded Minecraft library size total overflowed.")?;
        if total_downloaded > 4 * 1024 * 1024 * 1024 {
            return Err("Downloaded Minecraft libraries exceed the 4 GB installation safety limit.".into());
        }

        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let filename = destination.file_name().and_then(|name| name.to_str())
            .ok_or("Library destination filename is invalid.")?;
        let parent = destination.parent().ok_or("Library destination has no parent directory.")?;
        let temporary = parent.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)
            .map_err(|error| format!("Could not create temporary library file: {error}"))?;
        if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&temporary);
            return Err(format!("Could not write temporary library {relative}: {error}"));
        }
        drop(file);
        if let Err(error) = fs::rename(&temporary, &destination) {
            let _ = fs::remove_file(&temporary);
            return Err(format!("Could not finalize library {relative}: {error}"));
        }
        installed += 1;
    }

    Ok(serde_json::json!({
        "version": version_id,
        "installed_count": installed,
        "already_valid_count": already_valid,
        "legacy_unverified_count": legacy_unverified,
        "already_present_unverified_count": already_present_unverified,
        "message": format!("Installed {installed} libraries; {already_valid} existing files passed SHA-1 verification; {already_present_unverified} existing legacy files were retained without checksum verification. {legacy_unverified} legacy artifacts did not publish SHA-1 metadata.")
    }))
}


fn is_trusted_mojang_asset_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some("resources.download.minecraft.net")
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn asset_destination(game_dir: &std::path::Path, relative: &str) -> Result<PathBuf, String> {
    validate_library_path(relative)?;
    let mut destination = game_dir.to_path_buf();
    let parts: Vec<&str> = relative.split('/').collect();
    for part in &parts[..parts.len() - 1] {
        destination.push(part);
        ensure_real_directory(&destination)?;
    }
    destination.push(parts[parts.len() - 1]);
    Ok(destination)
}

async fn download_verified_asset(
    client: &reqwest::Client,
    game_dir: &std::path::Path,
    relative_path: &str,
    url: &str,
    expected_sha1: &str,
    expected_size: u64,
    maximum_size: u64,
) -> Result<bool, String> {
    validate_library_path(relative_path)?;
    if !is_sha1(expected_sha1) || expected_size > maximum_size {
        return Err(format!("Asset {relative_path} has invalid checksum or size metadata."));
    }
    let destination = asset_destination(game_dir, relative_path)?;
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.file_type().is_file() => {
            if metadata.len() != expected_size {
                return Err(format!("Existing asset {relative_path} has the wrong size and was preserved."));
            }
            let bytes = fs::read(&destination)
                .map_err(|error| format!("Could not verify existing asset {relative_path}: {error}"))?;
            if bytes.len() as u64 == expected_size && sha1_hex(&bytes).eq_ignore_ascii_case(expected_sha1) {
                return Ok(false);
            }
            return Err(format!("Existing asset {relative_path} failed integrity verification and was preserved."));
        }
        Ok(_) => return Err(format!("Asset destination {relative_path} is not a regular file; it was preserved.")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect asset destination {relative_path}: {error}")),
    }

    let mut response = client.get(url).send().await
        .map_err(|error| format!("Could not download asset {relative_path}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Asset download failed for {relative_path}: {error}"))?;
    if !is_trusted_mojang_asset_url(response.url().as_str()) {
        return Err(format!("Asset {relative_path} redirected to an unapproved download origin."));
    }
    if response.content_length().is_some_and(|size| size != expected_size) {
        return Err(format!("Asset {relative_path} response size does not match Mojang metadata."));
    }
    if expected_size > maximum_size {
        return Err(format!("Asset {relative_path} exceeds its download safety limit."));
    }

    let mut bytes = Vec::with_capacity(expected_size.min(16 * 1024 * 1024) as usize);
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Could not read asset {relative_path}: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) as u64 > expected_size
            || bytes.len().saturating_add(chunk.len()) as u64 > maximum_size
        {
            return Err(format!("Asset {relative_path} exceeded its declared or maximum download size."));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() as u64 != expected_size || !sha1_hex(&bytes).eq_ignore_ascii_case(expected_sha1) {
        return Err(format!("Asset {relative_path} failed size or SHA-1 integrity verification; it was not installed."));
    }

    let parent = destination.parent().ok_or("Asset destination has no parent directory.")?;
    let filename = destination.file_name().and_then(|name| name.to_str())
        .ok_or("Asset destination filename is invalid.")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temporary = parent.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)
        .map_err(|error| format!("Could not create temporary asset file: {error}"))?;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not write temporary asset {relative_path}: {error}"));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary, &destination) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not finalize asset {relative_path}: {error}"));
    }
    Ok(true)
}

#[tauri::command]
async fn download_minecraft_assets(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    let metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let index = &metadata["assetIndex"];
    let index_id = index["id"].as_str().ok_or("Minecraft metadata has no asset-index identifier.")?;
    if !safe_version(index_id) {
        return Err("Minecraft metadata contains an unsafe asset-index identifier.".into());
    }
    let index_url = index["url"].as_str().ok_or("Minecraft metadata has no asset-index URL.")?;
    let index_sha1 = index["sha1"].as_str().ok_or("Minecraft metadata has no asset-index SHA-1 checksum.")?;
    let index_size = index["size"].as_u64().ok_or("Minecraft metadata has no valid asset-index size.")?;
    if !is_trusted_mojang_metadata_url(index_url) || !is_sha1(index_sha1)
        || index_size == 0 || index_size > 32 * 1024 * 1024
    {
        return Err("Minecraft asset-index metadata failed URL, checksum, or size validation.".into());
    }

    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let client = http_client()?;
    let mut response = client.get(index_url).send().await
        .map_err(|error| format!("Could not download Minecraft asset index: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Minecraft asset-index request failed: {error}"))?;
    if !is_trusted_mojang_metadata_url(response.url().as_str()) {
        return Err("Minecraft asset index redirected to an unapproved origin.".into());
    }
    if response.content_length().is_some_and(|size| size != index_size) {
        return Err("Minecraft asset-index response size does not match Mojang metadata.".into());
    }
    let mut index_bytes = Vec::with_capacity(index_size as usize);
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Could not read Minecraft asset index: {error}"))?
    {
        if index_bytes.len().saturating_add(chunk.len()) as u64 > index_size {
            return Err("Minecraft asset index exceeded its declared size.".into());
        }
        index_bytes.extend_from_slice(&chunk);
    }
    if index_bytes.len() as u64 != index_size || !sha1_hex(&index_bytes).eq_ignore_ascii_case(index_sha1) {
        return Err("Minecraft asset index failed size or SHA-1 integrity verification.".into());
    }
    let asset_index: Value = serde_json::from_slice(&index_bytes)
        .map_err(|error| format!("Minecraft asset index contains invalid JSON: {error}"))?;
    let objects = asset_index["objects"].as_object()
        .ok_or("Minecraft asset index does not contain an objects map.")?;
    if objects.len() > 500_000 {
        return Err("Minecraft asset index contains too many objects.".into());
    }

    let index_path = format!("assets/indexes/{index_id}.json");
    let index_destination = asset_destination(&game_dir, &index_path)?;
    match fs::symlink_metadata(&index_destination) {
        Ok(metadata) if metadata.file_type().is_file() => {
            if metadata.len() != index_size {
                return Err("Existing asset index has the wrong size and was preserved.".into());
            }
            let existing = fs::read(&index_destination)
                .map_err(|error| format!("Could not inspect existing asset index: {error}"))?;
            if existing.len() as u64 != index_size || !sha1_hex(&existing).eq_ignore_ascii_case(index_sha1) {
                return Err("Existing asset index failed integrity verification and was preserved.".into());
            }
        }
        Ok(_) => return Err("Asset-index destination is not a regular file; it was preserved.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = index_destination.parent().ok_or("Asset-index destination has no parent directory.")?;
            let filename = index_destination.file_name().and_then(|name| name.to_str())
                .ok_or("Asset-index filename is invalid.")?;
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
            let temporary = parent.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)
                .map_err(|error| format!("Could not create temporary asset-index file: {error}"))?;
            if let Err(error) = file.write_all(&index_bytes).and_then(|_| file.sync_all()) {
                drop(file);
                let _ = fs::remove_file(&temporary);
                return Err(format!("Could not write asset index: {error}"));
            }
            drop(file);
            if let Err(error) = fs::rename(&temporary, &index_destination) {
                let _ = fs::remove_file(&temporary);
                return Err(format!("Could not finalize asset index: {error}"));
            }
        }
        Err(error) => return Err(format!("Could not inspect asset-index destination: {error}")),
    }

    let mut total_size = 0u64;
    for object in objects.values() {
        let hash = object["hash"].as_str().ok_or("An asset object has no SHA-1 hash.")?;
        let size = object["size"].as_u64().ok_or("An asset object has no valid size.")?;
        if !is_sha1(hash) || size > 100 * 1024 * 1024 {
            return Err("Minecraft asset index contains an invalid hash or an asset larger than 100 MB.".into());
        }
        total_size = total_size.checked_add(size).ok_or("Minecraft asset size total overflowed.")?;
        if total_size > 8 * 1024 * 1024 * 1024 {
            return Err("Minecraft asset set exceeds the 8 GB installation safety limit.".into());
        }
    }

    let mut downloaded = 0usize;
    let mut already_valid = 0usize;
    for object in objects.values() {
        let hash = object["hash"].as_str().ok_or("An asset object has no SHA-1 hash.")?;
        let size = object["size"].as_u64().ok_or("An asset object has no valid size.")?;
        let relative = format!("assets/objects/{}/{}", &hash[..2], hash);
        let url = format!("https://resources.download.minecraft.net/{}/{}", &hash[..2], hash);
        if !is_trusted_mojang_asset_url(&url) {
            return Err("Minecraft asset object URL failed origin validation.".into());
        }
        if download_verified_asset(&client, &game_dir, &relative, &url, hash, size, 100 * 1024 * 1024).await? {
            downloaded += 1;
        } else {
            already_valid += 1;
        }
    }

    Ok(serde_json::json!({
        "version": version_id,
        "asset_index": index_id,
        "asset_count": objects.len(),
        "downloaded_count": downloaded,
        "already_valid_count": already_valid,
        "total_size": total_size,
        "message": format!("Downloaded {downloaded} verified assets for Minecraft {version_id}; {already_valid} existing assets passed SHA-1 verification.")
    }))
}


fn validate_native_archive_entry(value: &str) -> Result<(), String> {
    let normalized = value.replace('\\', "/");
    let path = normalized.trim_end_matches('/');
    if path.is_empty() || path.starts_with('/') || path.len() > 512
        || path.split('/').any(|part| part.is_empty() || part == "." || part == ".."
            || part.contains(':') || part.chars().any(char::is_control))
    {
        return Err("Native archive contains an unsafe entry path.".into());
    }
    Ok(())
}


fn collect_native_files(
    root: &std::path::Path,
    current: &std::path::Path,
    files: &mut Vec<Value>,
    total_size: &mut u64,
) -> Result<(), String> {
    let entries = fs::read_dir(current)
        .map_err(|error| format!("Could not inspect extracted native directory: {error}"))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read extracted native entry: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("Could not inspect extracted native entry: {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err("Extracted native directory contains a symbolic link; it was not activated.".into());
        }
        if metadata.file_type().is_dir() {
            collect_native_files(root, &path, files, total_size)?;
            continue;
        }
        if !metadata.file_type().is_file() {
            return Err("Extracted native directory contains an unsupported filesystem entry.".into());
        }
        let relative = path.strip_prefix(root)
            .map_err(|_| "Extracted native file escaped its staging directory.")?
            .to_string_lossy()
            .replace('\\', "/");
        if relative == ".hyper-native-manifest.json" {
            continue;
        }
        validate_native_archive_entry(&relative)?;
        if files.len() >= 10_000 {
            return Err("Native extraction produced too many files.".into());
        }
        *total_size = total_size.checked_add(metadata.len())
            .ok_or("Native extraction size total overflowed.")?;
        if *total_size > 512 * 1024 * 1024 {
            return Err("Native extraction exceeds the 512 MB total safety limit.".into());
        }
        let bytes = fs::read(&path)
            .map_err(|error| format!("Could not verify extracted native file {relative}: {error}"))?;
        files.push(serde_json::json!({
            "path": relative,
            "size": bytes.len(),
            "sha1": sha1_hex(&bytes)
        }));
    }
    Ok(())
}

fn native_directory_matches(root: &std::path::Path, archive_fingerprint: &str) -> Result<bool, String> {
    let marker = root.join(".hyper-native-manifest.json");
    let metadata = match fs::symlink_metadata(&marker) {
        Ok(metadata) if metadata.file_type().is_file() => metadata,
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("Could not inspect native extraction manifest: {error}")),
    };
    if metadata.len() > 2 * 1024 * 1024 {
        return Ok(false);
    }
    let bytes = fs::read(&marker)
        .map_err(|error| format!("Could not read native extraction manifest: {error}"))?;
    let manifest: Value = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(_) => return Ok(false),
    };
    if manifest["archive_fingerprint"].as_str() != Some(archive_fingerprint) {
        return Ok(false);
    }
    let expected = manifest["files"].as_array()
        .ok_or("Native extraction manifest has no file list.")?;
    let mut actual = Vec::new();
    let mut total_size = 0u64;
    collect_native_files(root, root, &mut actual, &mut total_size)?;
    actual.sort_by(|left, right| left["path"].as_str().unwrap_or("").cmp(right["path"].as_str().unwrap_or("")));
    let mut expected_sorted = expected.clone();
    expected_sorted.sort_by(|left, right| left["path"].as_str().unwrap_or("").cmp(right["path"].as_str().unwrap_or("")));
    Ok(actual == expected_sorted)
}

#[tauri::command]
async fn extract_minecraft_natives(version_id: String) -> Result<String, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    if !cfg!(windows) {
        return Err("Native archive extraction is currently implemented for Windows builds only.".into());
    }

    let resolved = resolve_minecraft_libraries(version_id.clone()).await?;
    let artifacts = resolved["libraries"].as_array()
        .ok_or("Resolved Minecraft library list is invalid.")?;
    let native_artifacts: Vec<&Value> = artifacts.iter().filter(|artifact| artifact["native"] == true).collect();
    let native_count = native_artifacts.len();
    let mut fingerprint_parts: Vec<String> = native_artifacts.iter().map(|artifact| {
        format!("{}:{}:{}", artifact["path"].as_str().unwrap_or(""), artifact["sha1"].as_str().unwrap_or(""), artifact["extract_excludes"])
    }).collect();
    fingerprint_parts.sort();
    let archive_fingerprint = sha1_hex(fingerprint_parts.join("\n").as_bytes());
    if native_artifacts.is_empty() {
        return Ok(format!("No native libraries are required for Minecraft {version_id} on this platform."));
    }

    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let versions_root = game_dir.join("versions");
    ensure_real_directory(&versions_root)?;
    let version_dir = versions_root.join(&version_id);
    ensure_real_directory(&version_dir)?;
    for filename in [format!("{version_id}.jar"), format!("{version_id}.json")] {
        let path = version_dir.join(filename);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|_| format!("Minecraft {version_id} must have its verified client JAR and version JSON installed before native extraction."))?;
        if !metadata.file_type().is_file() {
            return Err("Minecraft version installation contains a non-regular file; it was preserved.".into());
        }
    }

    let destination = version_dir.join(format!("{version_id}-natives"));
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            if native_directory_matches(&destination, &archive_fingerprint)? {
                return Ok(format!("Verified native libraries for Minecraft {version_id} are already extracted."));
            }
            return Err(format!("Native directory {} already exists but does not match the verified extraction manifest; it was preserved.", destination.display()));
        }
        Ok(_) => return Err("Native destination is not a real directory; it was preserved.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect native destination: {error}")),
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let staging = version_dir.join(format!(".hyper-natives-{}-{nonce}", std::process::id()));
    fs::create_dir(&staging)
        .map_err(|error| format!("Could not create native extraction staging directory: {error}"))?;

    const POWERSHELL_SCRIPT: &str = r#"
param(
    [Parameter(Mandatory=$true)][string]$Archive,
    [Parameter(Mandatory=$true)][string]$Destination,
    [string]$ExcludeJson = '[]'
)
$ErrorActionPreference = 'Stop'
$excludes = @()
if (-not [string]::IsNullOrWhiteSpace($ExcludeJson)) { $excludes = @(ConvertFrom-Json -InputObject $ExcludeJson) }
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$root = [System.IO.Path]::GetFullPath($Destination).TrimEnd([System.IO.Path]::DirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar
$zip = [System.IO.Compression.ZipFile]::OpenRead($Archive)
try {
    [long]$total = 0
    foreach ($entry in $zip.Entries) {
        $name = $entry.FullName.Replace('\', '/')
        $trimmed = $name.TrimEnd('/')
        $excluded = $false
        foreach ($prefix in $excludes) {
            if ($prefix -is [string] -and $name.StartsWith($prefix.Replace('', '/'), [System.StringComparison]::OrdinalIgnoreCase)) {
                $excluded = $true
                break
            }
        }
        if ($excluded) { continue }
        if ([string]::IsNullOrWhiteSpace($trimmed) -or $name.StartsWith('/') -or $name.Contains(':') -or $trimmed.Split('/') -contains '.' -or $trimmed.Split('/') -contains '..' -or $trimmed.Split('/') -contains '') {
            throw "Unsafe ZIP entry path: $name"
        }
        $unixMode = ($entry.ExternalAttributes -shr 16) -band 0xF000
        if ($unixMode -eq 0xA000) { throw "Symbolic links are not allowed in native archives." }
        $total += $entry.Length
        if ($entry.Length -gt 104857600 -or $total -gt 536870912) { throw "Native archive exceeds extraction size limits." }
        $target = [System.IO.Path]::GetFullPath([System.IO.Path]::Combine($root, $trimmed.Replace('/', [System.IO.Path]::DirectorySeparatorChar)))
        if (-not $target.StartsWith($root, [System.StringComparison]::OrdinalIgnoreCase)) { throw "ZIP entry escaped the native destination." }
        if ($entry.Name -eq '') {
            [System.IO.Directory]::CreateDirectory($target) | Out-Null
            continue
        }
        $parent = [System.IO.Path]::GetDirectoryName($target)
        [System.IO.Directory]::CreateDirectory($parent) | Out-Null
        $input = $entry.Open()
        try {
            $output = [System.IO.File]::Open($target, [System.IO.FileMode]::CreateNew, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
            try { $input.CopyTo($output) } finally { $output.Dispose() }
        } finally { $input.Dispose() }
    }
} finally {
    $zip.Dispose()
}
"#;

    let script_path = env::temp_dir().join(format!("hyper-native-extract-{}-{nonce}.ps1", std::process::id()));
    if let Err(error) = write_new_file(&script_path, POWERSHELL_SCRIPT.as_bytes()) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    for artifact in native_artifacts {
        let relative = match artifact["path"].as_str() {
            Some(path) => path,
            None => {
                let _ = fs::remove_file(&script_path);
                let _ = fs::remove_dir_all(&staging);
                return Err("A native library has no destination path.".into());
            }
        };
        if let Err(error) = validate_library_path(relative) {
            let _ = fs::remove_file(&script_path);
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
        if let Some(excludes) = artifact["extract_excludes"].as_array() {
            for exclude in excludes {
                let Some(exclude) = exclude.as_str() else {
                    let _ = fs::remove_file(&script_path);
                    let _ = fs::remove_dir_all(&staging);
                    return Err("Native archive exclusion metadata contains a non-string entry.".into());
                };
                if let Err(error) = validate_native_archive_entry(exclude) {
                    let _ = fs::remove_file(&script_path);
                    let _ = fs::remove_dir_all(&staging);
                    return Err(error);
                }
            }
        }
        let archive = asset_destination(&game_dir, &format!("libraries/{relative}"))?;
        let metadata = match fs::symlink_metadata(&archive) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            Ok(_) => {
                let _ = fs::remove_file(&script_path);
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Native archive {} is not a regular file.", archive.display()));
            }
            Err(error) => {
                let _ = fs::remove_file(&script_path);
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Native archive {} is missing: {error}", archive.display()));
            }
        };
        if metadata.len() > 256 * 1024 * 1024 {
            let _ = fs::remove_file(&script_path);
            let _ = fs::remove_dir_all(&staging);
            return Err("A native archive exceeds the 256 MB safety limit.".into());
        }
        let archive_bytes = match fs::read(&archive) {
            Ok(bytes) => bytes,
            Err(error) => {
                let _ = fs::remove_file(&script_path);
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Could not read native archive {}: {error}", archive.display()));
            }
        };
        let expected_hash = artifact["sha1"].as_str().unwrap_or("");
        let expected_size = artifact["size"].as_u64().unwrap_or(0);
        if !is_sha1(expected_hash) || expected_size != metadata.len()
            || !sha1_hex(&archive_bytes).eq_ignore_ascii_case(expected_hash)
            || !archive_bytes.starts_with(b"PK\x03\x04")
        {
            let _ = fs::remove_file(&script_path);
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("Native archive {} failed SHA-1, size, or ZIP-signature verification.", archive.display()));
        }
        drop(archive_bytes);

        let output = Command::new("powershell.exe")
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script_path)
            .arg("-Archive").arg(&archive)
            .arg("-Destination").arg(&staging)
            .arg("-ExcludeJson").arg(serde_json::to_string(&artifact["extract_excludes"]).unwrap_or_else(|_| "[]".into()))
            .output();
        let output = match output {
            Ok(output) => output,
            Err(error) => {
                let _ = fs::remove_file(&script_path);
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Could not start the Windows native extractor: {error}"));
            }
        };
        if !output.status.success() {
            let _ = fs::remove_file(&script_path);
            let _ = fs::remove_dir_all(&staging);
            let detail = String::from_utf8_lossy(&output.stderr);
            let detail: String = detail.trim().chars().take(500).collect();
            return Err(if detail.is_empty() {
                "Native archive extraction failed; the staging directory was removed.".into()
            } else {
                format!("Native archive extraction failed: {detail}")
            });
        }
    }
    let _ = fs::remove_file(&script_path);
    let mut native_files = Vec::new();
    let mut native_total_size = 0u64;
    if let Err(error) = collect_native_files(&staging, &staging, &mut native_files, &mut native_total_size) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    native_files.sort_by(|left: &Value, right: &Value| left["path"].as_str().unwrap_or("").cmp(right["path"].as_str().unwrap_or("")));
    let native_manifest = serde_json::json!({
        "archive_fingerprint": archive_fingerprint,
        "files": native_files
    });
    let native_manifest_bytes = serde_json::to_vec_pretty(&native_manifest)
        .map_err(|error| format!("Could not encode native extraction manifest: {error}"))?;
    if native_manifest_bytes.len() > 2 * 1024 * 1024 {
        let _ = fs::remove_dir_all(&staging);
        return Err("Native extraction manifest exceeds the 2 MB safety limit.".into());
    }
    if let Err(error) = write_new_file(&staging.join(".hyper-native-manifest.json"), &native_manifest_bytes) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    if let Err(error) = fs::rename(&staging, &destination) {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Could not finalize native libraries; existing game files were preserved: {error}"));
    }
    Ok(format!("Extracted {native_count} verified native archives to {}", destination.display()))
}


fn is_trusted_mojang_runtime_index_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some("launchermeta.mojang.com")
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn mojang_runtime_platform_key() -> Result<&'static str, String> {
    if env::consts::OS != "windows" {
        return Err("Mojang managed Java runtime provisioning is currently available for Windows only.".into());
    }
    match env::consts::ARCH {
        "x86_64" => Ok("windows-x64"),
        "x86" | "i686" => Ok("windows-x86"),
        "aarch64" => Ok("windows-arm64"),
        other => Err(format!("Unsupported Windows Java runtime architecture: {other}")),
    }
}


fn write_atomic_new_file(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().ok_or("Download destination has no parent directory.")?;
    ensure_real_directory(parent)?;
    let filename = path.file_name().and_then(|name| name.to_str())
        .ok_or("Download destination filename is invalid.")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temporary = parent.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
    if let Err(error) = write_new_file(&temporary, bytes) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not finalize downloaded file {}: {error}", path.display()));
    }
    Ok(())
}

async fn download_verified_runtime_file(
    client: &reqwest::Client,
    root: &std::path::Path,
    relative: &str,
    url: &str,
    hash: &str,
    size: u64,
) -> Result<(), String> {
    validate_library_path(relative)?;
    if !is_trusted_mojang_game_download_url(url) || !is_sha1(hash)
        || size > 256 * 1024 * 1024
    {
        return Err(format!("Java runtime file {relative} has unsafe URL, checksum, or size metadata."));
    }
    let mut destination = root.to_path_buf();
    let parts: Vec<&str> = relative.split('/').collect();
    for part in &parts[..parts.len() - 1] {
        destination.push(part);
        ensure_real_directory(&destination)?;
    }
    destination.push(parts[parts.len() - 1]);
    let mut response = client.get(url).send().await
        .map_err(|error| format!("Could not download Java runtime file {relative}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Java runtime download failed for {relative}: {error}"))?;
    if !is_trusted_mojang_game_download_url(response.url().as_str()) {
        return Err(format!("Java runtime file {relative} redirected to an unapproved origin."));
    }
    if response.content_length().is_some_and(|actual| actual != size) {
        return Err(format!("Java runtime file {relative} response size does not match Mojang metadata."));
    }
    let mut bytes = Vec::with_capacity(size.min(16 * 1024 * 1024) as usize);
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Could not read Java runtime file {relative}: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) as u64 > size {
            return Err(format!("Java runtime file {relative} exceeded its declared size."));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() as u64 != size || !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
        return Err(format!("Java runtime file {relative} failed size or SHA-1 verification."));
    }
    write_atomic_new_file(&destination, &bytes)
}

#[tauri::command]
async fn ensure_java_runtime(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    if !cfg!(windows) {
        return Err("Managed Mojang Java runtime installation is currently supported on Windows only.".into());
    }

    let version_metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let required_major = version_metadata["javaVersion"]["majorVersion"].as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_else(|| required_java_major(&version_id));
    let component = version_metadata["javaVersion"]["component"].as_str()
        .unwrap_or(if required_major <= 8 { "jre-legacy" } else if required_major <= 17 { "java-runtime-gamma" } else { "java-runtime-delta" });
    if !safe_version(component) {
        return Err("Minecraft metadata contains an unsafe Java runtime component.".into());
    }

    if let Ok(system_java) = detect_java() {
        if system_java["major"].as_u64().is_some_and(|major| major == required_major as u64) {
            return Ok(serde_json::json!({
                "managed": false,
                "major": required_major,
                "java_path": system_java["path"],
                "message": format!("Compatible system Java {} detected; using {}", required_major, system_java["path"].as_str().unwrap_or("the detected Java executable"))
            }));
        }
    }

    let platform = mojang_runtime_platform_key()?;
    const RUNTIME_INDEX_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
    let client = http_client()?;
    let index_response = client.get(RUNTIME_INDEX_URL).send().await
        .map_err(|error| format!("Could not reach Mojang Java runtime index: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Mojang Java runtime index request failed: {error}"))?;
    if !is_trusted_mojang_runtime_index_url(index_response.url().as_str()) {
        return Err("Mojang Java runtime index redirected to an unapproved origin.".into());
    }
    let runtime_index = read_json_limited(index_response, 8 * 1024 * 1024, "Mojang Java runtime index").await?;
    let releases = runtime_index[platform][component].as_array()
        .ok_or_else(|| format!("Mojang has no {component} runtime list for {platform}."))?;
    let release = releases.iter().find(|entry| entry["availability"]["progress"].as_u64() == Some(100))
        .or_else(|| releases.first())
        .ok_or_else(|| format!("Mojang has no available {component} runtime for {platform}."))?;
    let manifest_info = &release["manifest"];
    let manifest_url = manifest_info["url"].as_str().ok_or("Mojang runtime entry has no manifest URL.")?;
    let manifest_hash = manifest_info["sha1"].as_str().ok_or("Mojang runtime entry has no manifest SHA-1.")?;
    let manifest_size = manifest_info["size"].as_u64().ok_or("Mojang runtime entry has no manifest size.")?;
    if !is_trusted_mojang_metadata_url(manifest_url) || !is_sha1(manifest_hash)
        || manifest_size == 0 || manifest_size > 32 * 1024 * 1024
    {
        return Err("Mojang Java runtime manifest metadata failed URL, checksum, or size validation.".into());
    }
    let mut manifest_response = client.get(manifest_url).send().await
        .map_err(|error| format!("Could not download Java runtime manifest: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Java runtime manifest request failed: {error}"))?;
    if !is_trusted_mojang_metadata_url(manifest_response.url().as_str()) {
        return Err("Java runtime manifest redirected to an unapproved origin.".into());
    }
    if manifest_response.content_length().is_some_and(|size| size != manifest_size) {
        return Err("Java runtime manifest response size does not match Mojang metadata.".into());
    }
    let mut manifest_bytes = Vec::with_capacity(manifest_size as usize);
    while let Some(chunk) = manifest_response.chunk().await
        .map_err(|error| format!("Could not read Java runtime manifest: {error}"))?
    {
        if manifest_bytes.len().saturating_add(chunk.len()) as u64 > manifest_size {
            return Err("Java runtime manifest exceeded its declared size.".into());
        }
        manifest_bytes.extend_from_slice(&chunk);
    }
    if manifest_bytes.len() as u64 != manifest_size || !sha1_hex(&manifest_bytes).eq_ignore_ascii_case(manifest_hash) {
        return Err("Java runtime manifest failed size or SHA-1 verification.".into());
    }
    let manifest: Value = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| format!("Java runtime manifest contains invalid JSON: {error}"))?;
    let files = manifest["files"].as_object()
        .ok_or("Java runtime manifest does not contain a file map.")?;
    if files.is_empty() || files.len() > 20_000 {
        return Err("Java runtime manifest contains an invalid number of entries.".into());
    }
    let mut declared_runtime_size = 0u64;
    let mut manifest_has_java = false;
    for (relative, entry) in files {
        validate_library_path(relative)
            .map_err(|_| format!("Mojang runtime manifest contains an unsafe path: {relative}"))?;
        match entry["type"].as_str() {
            Some("directory") => {}
            Some("file") => {
                let download = &entry["downloads"]["raw"];
                let url = download["url"].as_str().ok_or_else(|| format!("Java runtime file {relative} has no raw download URL."))?;
                let hash = download["sha1"].as_str().ok_or_else(|| format!("Java runtime file {relative} has no SHA-1 checksum."))?;
                let size = download["size"].as_u64().ok_or_else(|| format!("Java runtime file {relative} has no valid size."))?;
                if !is_trusted_mojang_game_download_url(url) || !is_sha1(hash) || size > 256 * 1024 * 1024 {
                    return Err(format!("Java runtime file {relative} failed URL, checksum, or size validation."));
                }
                declared_runtime_size = declared_runtime_size.checked_add(size)
                    .ok_or("Java runtime size total overflowed.")?;
                if declared_runtime_size > 2 * 1024 * 1024 * 1024 {
                    return Err("Mojang Java runtime exceeds the 2 GB installation safety limit.".into());
                }
                if relative.eq_ignore_ascii_case("bin/java.exe") {
                    manifest_has_java = true;
                }
            }
            Some("link") => {
                let target = entry["target"].as_str()
                    .ok_or_else(|| format!("Java runtime link {relative} has no target."))?;
                validate_library_path(target)
                    .map_err(|_| format!("Java runtime link {relative} has an unsafe target."))?;
                if relative.eq_ignore_ascii_case("bin/java.exe") {
                    manifest_has_java = true;
                }
            }
            _ => return Err(format!("Mojang Java runtime contains an unsupported entry type at {relative}.")),
        }
    }
    if !manifest_has_java {
        return Err("Mojang Java runtime manifest does not contain bin/java.exe.".into());
    }

    let runtime_version = release["version"]["name"].as_str()
        .filter(|value| safe_version(value))
        .ok_or("Mojang Java runtime entry has an invalid version name.")?;
    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let runtime_root = game_dir.join("runtime");
    ensure_real_directory(&runtime_root)?;
    let component_dir = runtime_root.join(component);
    ensure_real_directory(&component_dir)?;
    let platform_dir = component_dir.join(platform);
    ensure_real_directory(&platform_dir)?;
    let destination = platform_dir.join(runtime_version);
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            for (relative, entry) in files {
                let path = destination.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
                match entry["type"].as_str() {
                    Some("directory") => {
                        let item = fs::symlink_metadata(&path)
                            .map_err(|_| format!("Existing Java runtime directory {relative} is missing; the runtime was preserved."))?;
                        if !item.file_type().is_dir() {
                            return Err(format!("Existing Java runtime path {relative} is not a real directory; it was preserved."));
                        }
                    }
                    Some("file") => {
                        let item = fs::symlink_metadata(&path)
                            .map_err(|_| format!("Existing Java runtime file {relative} is missing; the runtime was preserved."))?;
                        if !item.file_type().is_file() {
                            return Err(format!("Existing Java runtime file {relative} is not a regular file; it was preserved."));
                        }
                        let download = &entry["downloads"]["raw"];
                        let hash = download["sha1"].as_str().unwrap_or("");
                        let size = download["size"].as_u64().unwrap_or(u64::MAX);
                        if item.len() != size {
                            return Err(format!("Existing Java runtime file {relative} has the wrong size; it was preserved."));
                        }
                        let bytes = fs::read(&path)
                            .map_err(|error| format!("Could not verify existing Java runtime file {relative}: {error}"))?;
                        if bytes.len() as u64 != size || !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
                            return Err(format!("Existing Java runtime file {relative} failed SHA-1 verification; it was preserved."));
                        }
                    }
                    Some("link") => {
                        let target = entry["target"].as_str().unwrap_or("");
                        let target_path = destination.join(target.replace('/', std::path::MAIN_SEPARATOR_STR));
                        let item = fs::symlink_metadata(&path)
                            .map_err(|_| format!("Existing Java runtime link {relative} is missing; the runtime was preserved."))?;
                        let target_item = fs::symlink_metadata(&target_path)
                            .map_err(|_| format!("Existing Java runtime link target for {relative} is missing; the runtime was preserved."))?;
                        if !item.file_type().is_file() || !target_item.file_type().is_file() {
                            return Err(format!("Existing Java runtime link {relative} failed verification; it was preserved."));
                        }
                        let link_bytes = fs::read(&path)
                            .map_err(|error| format!("Could not verify existing Java runtime link {relative}: {error}"))?;
                        let target_bytes = fs::read(&target_path)
                            .map_err(|error| format!("Could not verify Java runtime link target for {relative}: {error}"))?;
                        if link_bytes != target_bytes {
                            return Err(format!("Existing Java runtime link {relative} differs from its target; it was preserved."));
                        }
                    }
                    _ => return Err(format!("Existing Java runtime contains an unsupported entry type at {relative}.")),
                }
            }
            let java = destination.join("bin").join("java.exe");
            let java_metadata = fs::symlink_metadata(&java)
                .map_err(|_| format!("Existing Mojang Java runtime {} is incomplete; it was preserved.", destination.display()))?;
            if !java_metadata.file_type().is_file() {
                return Err("Existing Java runtime executable is not a regular file; it was preserved.".into());
            }
            let output = Command::new(&java).arg("-version").output()
                .map_err(|error| format!("Existing managed Java runtime could not be started: {error}"))?;
            let text = String::from_utf8_lossy(&output.stderr).to_string() + &String::from_utf8_lossy(&output.stdout);
            let actual_major = parse_java_major(&text).ok_or("Existing managed Java runtime version could not be determined.")?;
            if !output.status.success() || actual_major != required_major {
                return Err("Existing managed Java runtime has an unexpected version; it was preserved.".into());
            }
            return Ok(serde_json::json!({
                "managed": true,
                "major": actual_major,
                "java_path": java.to_string_lossy(),
                "message": format!("Mojang Java {actual_major} runtime is already installed and verified.")
            }));
        }
        Ok(_) => return Err("Managed Java runtime destination is not a real directory; it was preserved.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect managed Java runtime: {error}")),
    }

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let staging = platform_dir.join(format!(".hyper-runtime-{}-{nonce}", std::process::id()));
    fs::create_dir(&staging)
        .map_err(|error| format!("Could not create Java runtime staging directory: {error}"))?;
    let mut runtime_links = Vec::<(String, String)>::new();
    for (relative, entry) in files {
        if validate_library_path(relative).is_err() {
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("Mojang runtime manifest contains an unsafe path: {relative}"));
        }
        match entry["type"].as_str() {
            Some("directory") => {
                let mut directory = staging.clone();
                for part in relative.split('/') {
                    directory.push(part);
                    if let Err(error) = ensure_real_directory(&directory) {
                        let _ = fs::remove_dir_all(&staging);
                        return Err(error);
                    }
                }
            }
            Some("file") => {
                let download = &entry["downloads"]["raw"];
                let url = download["url"].as_str().unwrap_or("");
                let hash = download["sha1"].as_str().unwrap_or("");
                let size = download["size"].as_u64().unwrap_or(u64::MAX);
                if let Err(error) = download_verified_runtime_file(&client, &staging, relative, url, hash, size).await {
                    let _ = fs::remove_dir_all(&staging);
                    return Err(error);
                }
            }
            Some("link") => {
                let target = entry["target"].as_str().unwrap_or("");
                runtime_links.push((relative.to_string(), target.to_string()));
            }
            _ => {
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Mojang Java runtime contains an unsupported entry type at {relative}."));
            }
        }
    }
    for (relative, target) in runtime_links {
        let mut source = staging.clone();
        for part in target.split('/') {
            source.push(part);
        }
        match fs::symlink_metadata(&source) {
            Ok(metadata) if metadata.file_type().is_file() => {}
            _ => {
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("Java runtime link target for {relative} is missing or is not a regular file."));
            }
        }
        let mut link_destination = staging.clone();
        for part in relative.split('/') {
            link_destination.push(part);
        }
        if let Some(parent) = link_destination.parent() {
            let mut current = staging.clone();
            let relative_parent = parent.strip_prefix(&staging)
                .map_err(|_| "Java runtime link destination escaped its staging directory.")?;
            for component in relative_parent.components() {
                current.push(component.as_os_str());
                if let Err(error) = ensure_real_directory(&current) {
                    let _ = fs::remove_dir_all(&staging);
                    return Err(error);
                }
            }
        }
        if let Err(error) = fs::copy(&source, &link_destination) {
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("Could not materialize Java runtime link {relative}: {error}"));
        }
    }
    let staged_java = staging.join("bin").join("java.exe");
    let output = Command::new(&staged_java).arg("-version").output()
        .map_err(|error| {
            let _ = fs::remove_dir_all(&staging);
            format!("Downloaded Mojang Java runtime could not be started: {error}")
        })?;
    let text = String::from_utf8_lossy(&output.stderr).to_string() + &String::from_utf8_lossy(&output.stdout);
    let actual_major = parse_java_major(&text).ok_or_else(|| {
        let _ = fs::remove_dir_all(&staging);
        "Downloaded Mojang Java runtime version could not be determined.".to_string()
    })?;
    if !output.status.success() || actual_major != required_major {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Downloaded Mojang Java runtime is Java {actual_major}, but Minecraft requires Java {required_major}."));
    }
    if let Err(error) = fs::rename(&staging, &destination) {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Could not finalize managed Java runtime; existing files were preserved: {error}"));
    }
    let java = destination.join("bin").join("java.exe");
    Ok(serde_json::json!({
        "managed": true,
        "major": actual_major,
        "java_path": java.to_string_lossy(),
        "message": format!("Installed and verified Mojang Java {actual_major} runtime to {}", java.display())
    }))
}



#[tauri::command]
async fn download_minecraft_logging_config(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    let metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let logging = &metadata["logging"]["client"];
    if !logging.is_object() {
        return Ok(serde_json::json!({
            "available": false,
            "message": "This Minecraft version does not publish a separate client logging configuration."
        }));
    }
    let file = &logging["file"];
    let id = file["id"].as_str().ok_or("Minecraft logging metadata has no file identifier.")?;
    let url = file["url"].as_str().ok_or("Minecraft logging metadata has no download URL.")?;
    let hash = file["sha1"].as_str().ok_or("Minecraft logging metadata has no SHA-1 checksum.")?;
    let size = file["size"].as_u64().ok_or("Minecraft logging metadata has no valid file size.")?;
    if !safe_version(id) || !is_trusted_mojang_game_download_url(url)
        || !is_sha1(hash) || size == 0 || size > 16 * 1024 * 1024
    {
        return Err("Minecraft logging configuration metadata failed path, URL, checksum, or size validation.".into());
    }
    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let relative = format!("assets/log_configs/{id}");
    let destination = asset_destination(&game_dir, &relative)?;
    match fs::symlink_metadata(&destination) {
        Ok(existing) if existing.file_type().is_file() => {
            if existing.len() != size {
                return Err("Existing logging configuration has the wrong size and was preserved.".into());
            }
            let bytes = fs::read(&destination)
                .map_err(|error| format!("Could not verify existing logging configuration: {error}"))?;
            if !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
                return Err("Existing logging configuration failed SHA-1 verification and was preserved.".into());
            }
            return Ok(serde_json::json!({
                "available": true,
                "path": destination.to_string_lossy(),
                "already_valid": true,
                "message": "Official Minecraft logging configuration is already installed and verified."
            }));
        }
        Ok(_) => return Err("Logging configuration destination is not a regular file; it was preserved.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect logging configuration destination: {error}")),
    }
    let client = http_client()?;
    download_verified_runtime_file(&client, &game_dir, &relative, url, hash, size).await?;
    Ok(serde_json::json!({
        "available": true,
        "path": destination.to_string_lossy(),
        "already_valid": false,
        "message": "Downloaded and verified the official Minecraft logging configuration."
    }))
}

#[tauri::command]
async fn prepare_minecraft_version(version_id: String) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    let client_result = install_vanilla_client(version_id.clone()).await?;
    let library_result = download_minecraft_libraries(version_id.clone()).await?;
    let asset_result = download_minecraft_assets(version_id.clone()).await?;
    let logging_result = download_minecraft_logging_config(version_id.clone()).await?;
    let native_result = extract_minecraft_natives(version_id.clone()).await?;
    let java_result = ensure_java_runtime(version_id.clone()).await?;
    Ok(serde_json::json!({
        "version": version_id,
        "client": client_result,
        "libraries": library_result,
        "assets": asset_result,
        "logging": logging_result,
        "natives": native_result,
        "java": java_result,
        "ready_to_authenticate": true,
        "ready_to_launch": false,
        "message": "Minecraft game files and a compatible Java runtime are prepared. Official Microsoft sign-in and the authenticated launch process are still required before Play can be enabled."
    }))
}


fn replace_launch_placeholders(value: &str, replacements: &std::collections::HashMap<String, String>) -> String {
    let mut result = value.to_string();
    for (key, replacement) in replacements {
        let placeholder = "$".to_string() + "{" + key + "}";
        result = result.replace(&placeholder, replacement);
    }
    result
}

fn split_legacy_minecraft_arguments(value: &str) -> Result<Vec<String>, String> {
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut characters = value.chars().peekable();
    while let Some(character) = characters.next() {
        if let Some(active_quote) = quote {
            if character == active_quote {
                quote = None;
            } else if character == '\\' && active_quote == '"' {
                match characters.peek().copied() {
                    Some('"') | Some('\\') => current.push(characters.next().unwrap_or_default()),
                    _ => current.push(character),
                }
            } else {
                current.push(character);
            }
            continue;
        }
        match character {
            '"' | '\'' => quote = Some(character),
            value if value.is_whitespace() => {
                if !current.is_empty() {
                    arguments.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }
    if quote.is_some() {
        return Err("Minecraft legacy argument string contains an unterminated quote.".into());
    }
    if !current.is_empty() {
        arguments.push(current);
    }
    Ok(arguments)
}

fn resolve_argument_entries(
    entries: &Value,
    platform: &MinecraftPlatform,
    replacements: &std::collections::HashMap<String, String>,
) -> Result<Vec<String>, String> {
    let array = entries.as_array().ok_or("Minecraft argument metadata is not an array.")?;
    let mut result = Vec::new();
    for entry in array {
        if let Some(value) = entry.as_str() {
            result.push(replace_launch_placeholders(value, replacements));
            continue;
        }
        if !entry.is_object() {
            return Err("Minecraft argument metadata contains an unsupported entry.".into());
        }
        let mut allowed = true;
        if let Some(rules) = entry["rules"].as_array() {
            if rules.is_empty() {
                allowed = false;
            } else {
                allowed = false;
                for rule in rules {
                    if minecraft_rule_matches(rule, platform)? {
                        allowed = match rule["action"].as_str() {
                            Some("allow") => true,
                            Some("disallow") => false,
                            _ => return Err("Minecraft argument metadata contains an invalid rule action.".into()),
                        };
                    }
                }
            }
        }
        if !allowed {
            continue;
        }
        let value = &entry["value"];
        if let Some(value) = value.as_str() {
            result.push(replace_launch_placeholders(value, replacements));
        } else if let Some(values) = value.as_array() {
            for value in values {
                let value = value.as_str().ok_or("Minecraft argument value array contains a non-string entry.")?;
                result.push(replace_launch_placeholders(value, replacements));
            }
        } else {
            return Err("Minecraft argument metadata has no valid value.".into());
        }
    }
    Ok(result)
}

#[tauri::command]
async fn build_launch_plan(version_id: String, profile_id: Option<String>, memory_mb: Option<u32>) -> Result<Value, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }
    let memory = memory_mb.unwrap_or(4096);
    if !(1024..=16384).contains(&memory) || memory % 256 != 0 {
        return Err("Memory allocation must be between 1024 and 16384 MB in 256 MB increments.".into());
    }
    let game_dir = match profile_id.as_deref() {
        Some(id) => profile_game_directory(id)?,
        None => PathBuf::from(get_game_directory()?),
    };
    ensure_real_directory(&game_dir)?;
    let versions_root = game_dir.join("versions");
    ensure_real_directory(&versions_root)?;
    let version_dir = versions_root.join(&version_id);
    ensure_real_directory(&version_dir)?;
    let metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let client_download = &metadata["downloads"]["client"];
    let client_hash = client_download["sha1"].as_str().ok_or("Minecraft client metadata has no SHA-1 checksum.")?;
    let client_size = client_download["size"].as_u64().ok_or("Minecraft client metadata has no valid size.")?;
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    let client_stat = fs::symlink_metadata(&client_jar)
        .map_err(|_| "Minecraft client JAR is missing. Run Prepare Selected Version first.")?;
    if !client_stat.file_type().is_file() || client_stat.len() != client_size {
        return Err("Minecraft client JAR is missing, unsafe, or has the wrong size.".into());
    }
    if client_size > 256 * 1024 * 1024 {
        return Err("Minecraft client JAR exceeds the 256 MB safety limit.".into());
    }
    let client_bytes = fs::read(&client_jar)
        .map_err(|error| format!("Could not verify Minecraft client JAR: {error}"))?;
    if !sha1_hex(&client_bytes).eq_ignore_ascii_case(client_hash) || !client_bytes.starts_with(b"PK\x03\x04") {
        return Err("Minecraft client JAR failed SHA-1 or ZIP-signature verification.".into());
    }

    let resolved = resolve_minecraft_libraries(version_id.clone()).await?;
    let artifacts = resolved["libraries"].as_array().ok_or("Resolved Minecraft library list is invalid.")?;
    let mut classpath_paths = Vec::new();
    let mut native_artifacts = Vec::new();
    for artifact in artifacts {
        let relative = artifact["path"].as_str().ok_or("A resolved Minecraft library has no path.")?;
        validate_library_path(relative)?;
        if artifact["native"] == true {
            native_artifacts.push(artifact.clone());
            continue;
        }
        let path = asset_destination(&game_dir, &format!("libraries/{relative}"))?;
        let stat = fs::symlink_metadata(&path)
            .map_err(|_| format!("Minecraft library {relative} is missing. Run Prepare Selected Version first."))?;
        if !stat.file_type().is_file() || stat.len() > 256 * 1024 * 1024 {
            return Err(format!("Minecraft library {relative} is not a valid regular file."));
        }
        if let Some(size) = artifact["size"].as_u64() {
            if stat.len() != size {
                return Err(format!("Minecraft library {relative} has the wrong size."));
            }
        }
        if let Some(hash) = artifact["sha1"].as_str() {
            let bytes = fs::read(&path)
                .map_err(|error| format!("Could not verify Minecraft library {relative}: {error}"))?;
            if !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
                return Err(format!("Minecraft library {relative} failed SHA-1 verification."));
            }
        }
        classpath_paths.push(path);
    }
    classpath_paths.push(client_jar.clone());

    let natives_directory = version_dir.join(format!("{version_id}-natives"));
    if !native_artifacts.is_empty() {
        let mut fingerprint_parts: Vec<String> = native_artifacts.iter().map(|artifact| {
            format!("{}:{}:{}", artifact["path"].as_str().unwrap_or(""), artifact["sha1"].as_str().unwrap_or(""), artifact["extract_excludes"])
        }).collect();
        fingerprint_parts.sort();
        let fingerprint = sha1_hex(fingerprint_parts.join("\n").as_bytes());
        if !native_directory_matches(&natives_directory, &fingerprint)? {
            return Err("Verified native libraries are not extracted or no longer match their manifest. Run Prepare Selected Version first.".into());
        }
    }

    let asset_index = &metadata["assetIndex"];
    let asset_index_id = asset_index["id"].as_str().ok_or("Minecraft metadata has no asset-index identifier.")?;
    let asset_index_hash = asset_index["sha1"].as_str().ok_or("Minecraft metadata has no asset-index checksum.")?;
    let asset_index_size = asset_index["size"].as_u64().ok_or("Minecraft metadata has no asset-index size.")?;
    if !safe_version(asset_index_id) {
        return Err("Minecraft asset-index identifier is unsafe.".into());
    }
    let asset_index_path = asset_destination(&game_dir, &format!("assets/indexes/{asset_index_id}.json"))?;
    let asset_index_stat = fs::symlink_metadata(&asset_index_path)
        .map_err(|_| "Minecraft asset index is missing. Run Prepare Selected Version first.")?;
    if !asset_index_stat.file_type().is_file() || asset_index_stat.len() != asset_index_size
        || asset_index_size > 32 * 1024 * 1024
    {
        return Err("Minecraft asset index is unsafe or has the wrong size.".into());
    }
    let asset_index_bytes = fs::read(&asset_index_path)
        .map_err(|error| format!("Could not verify Minecraft asset index: {error}"))?;
    if !sha1_hex(&asset_index_bytes).eq_ignore_ascii_case(asset_index_hash) {
        return Err("Minecraft asset index failed SHA-1 verification.".into());
    }

    let logging_argument = metadata["logging"]["client"]["argument"].as_str();
    let logging_file = &metadata["logging"]["client"]["file"];
    let logging_path = if let Some(id) = logging_file["id"].as_str() {
        if !safe_version(id) {
            return Err("Minecraft logging configuration identifier is unsafe.".into());
        }
        let path = asset_destination(&game_dir, &format!("assets/log_configs/{id}"))?;
        let hash = logging_file["sha1"].as_str().ok_or("Minecraft logging metadata has no SHA-1 checksum.")?;
        let size = logging_file["size"].as_u64().ok_or("Minecraft logging metadata has no size.")?;
        let stat = fs::symlink_metadata(&path)
            .map_err(|_| "Minecraft logging configuration is missing. Run Prepare Selected Version first.")?;
        if !stat.file_type().is_file() || stat.len() != size || size > 16 * 1024 * 1024 {
            return Err("Minecraft logging configuration has an invalid size or file type.".into());
        }
        let bytes = fs::read(&path)
            .map_err(|error| format!("Could not verify Minecraft logging configuration: {error}"))?;
        if !sha1_hex(&bytes).eq_ignore_ascii_case(hash) {
            return Err("Minecraft logging configuration failed SHA-1 verification.".into());
        }
        Some(path)
    } else {
        None
    };

    let java = ensure_java_runtime(version_id.clone()).await?;
    let java_path = java["java_path"].as_str().ok_or("Java runtime setup did not return an executable path.")?;
    let classpath = env::join_paths(&classpath_paths)
        .map_err(|error| format!("Could not construct Minecraft classpath: {error}"))?
        .to_string_lossy().to_string();
    let natives_path = if native_artifacts.is_empty() { version_dir.clone() } else { natives_directory };
    let mut replacements = std::collections::HashMap::new();
    replacements.insert("classpath".into(), classpath.clone());
    replacements.insert("classpath_separator".into(), ";".into());
    replacements.insert("natives_directory".into(), natives_path.to_string_lossy().to_string());
    replacements.insert("launcher_name".into(), "HyPeR Client".into());
    replacements.insert("launcher_version".into(), env!("CARGO_PKG_VERSION").into());
    replacements.insert("version_name".into(), version_id.clone());
    replacements.insert("game_directory".into(), game_dir.to_string_lossy().to_string());
    replacements.insert("assets_root".into(), game_dir.join("assets").to_string_lossy().to_string());
    replacements.insert("assets_index_name".into(), asset_index_id.into());
    replacements.insert("user_properties".into(), "{}".into());
    replacements.insert("version_type".into(), "release".into());
    replacements.insert("resolution_width".into(), "854".into());
    replacements.insert("resolution_height".into(), "480".into());
    let platform = current_platform()?;
    let mut jvm_arguments = if metadata["arguments"]["jvm"].is_array() {
        resolve_argument_entries(&metadata["arguments"]["jvm"], &platform, &replacements)?
    } else {
        Vec::new()
    };
    if let (Some(argument), Some(path)) = (logging_argument, logging_path.as_ref()) {
        jvm_arguments.push(replace_launch_placeholders(
            argument,
            &std::collections::HashMap::from([("path".to_string(), path.to_string_lossy().to_string())])
        ));
    }
    if !jvm_arguments.iter().any(|argument| argument.starts_with("-Xmx")) {
        jvm_arguments.push(format!("-Xmx{memory}M"));
    }
    if !jvm_arguments.iter().any(|argument| argument.starts_with("-Xms")) {
        jvm_arguments.push("-Xms256M".into());
    }
    if !jvm_arguments.iter().any(|argument| argument.starts_with("-Djava.library.path=")) {
        jvm_arguments.push(format!("-Djava.library.path={}", natives_path.display()));
    }
    if let Some(classpath_flag) = jvm_arguments.iter().position(|argument| argument == "-cp" || argument == "-classpath") {
        if jvm_arguments.get(classpath_flag + 1).is_some() {
            jvm_arguments[classpath_flag + 1] = classpath.clone();
        } else {
            jvm_arguments.push(classpath.clone());
        }
    } else {
        jvm_arguments.push("-cp".into());
        jvm_arguments.push(classpath.clone());
    }
    jvm_arguments.push("-Dminecraft.launcher.brand=HyPeR Client".into());
    jvm_arguments.push(format!("-Dminecraft.launcher.version={}", env!("CARGO_PKG_VERSION")));

    let game_arguments = if metadata["arguments"]["game"].is_array() {
        resolve_argument_entries(&metadata["arguments"]["game"], &platform, &replacements)?
    } else if let Some(legacy) = metadata["minecraftArguments"].as_str() {
        split_legacy_minecraft_arguments(legacy)?
            .iter()
            .map(|argument| replace_launch_placeholders(argument, &replacements))
            .collect()
    } else {
        return Err("Minecraft metadata has no supported game argument format.".into());
    };
    let main_class = metadata["mainClass"].as_str().ok_or("Minecraft metadata has no main class.")?;
    Ok(serde_json::json!({
        "version": version_id,
        "profile_id": profile_id,
        "memory_mb": memory,
        "java_path": java_path,
        "main_class": main_class,
        "jvm_arguments": jvm_arguments,
        "game_arguments": game_arguments,
        "classpath_entry_count": classpath_paths.len(),
        "native_library_count": native_artifacts.len(),
        "assets_index": asset_index_id,
        "requires_authentication": true,
        "required_auth_fields": ["auth_player_name", "auth_uuid", "auth_access_token", "user_type"],
        "ready_to_launch": false,
        "message": "Launch arguments and the classpath are prepared. Official Microsoft authentication and secure token storage must be completed before the game process can be started."
    }))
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
    read_json_limited(response, 8 * 1024 * 1024, "Modrinth search response").await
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
    let version_response = client.get(format!("https://api.modrinth.com/v2/project/{project_id}/version"))
        .query(&[("game_versions", serde_json::to_string(&vec![game_version.clone()]).map_err(|e| format!("Could not encode game version: {e}"))?), ("loaders", serde_json::to_string(&vec![loader.clone()]).map_err(|e| format!("Could not encode loader: {e}"))?)])
        .send().await.map_err(|e| format!("Could not reach Modrinth: {e}"))?
        .error_for_status().map_err(|e| format!("Modrinth version lookup failed: {e}"))?;
    let response = read_json_limited(version_response, 16 * 1024 * 1024, "Modrinth project versions").await?;

    let versions = response.as_array().ok_or("Modrinth returned no compatible versions")?;
    let compatible_version = versions.iter().find(|version| {
        version["game_versions"].as_array().is_some_and(|supported| {
            supported.iter().any(|entry| entry.as_str() == Some(game_version.as_str()))
        }) && version["loaders"].as_array().is_some_and(|supported| {
            supported.iter().any(|entry| entry.as_str() == Some(loader.as_str()))
        })
    }).ok_or("Modrinth returned no version that explicitly matches the requested Minecraft version and loader.")?;
    let required_dependencies = modrinth_required_dependencies(compatible_version)?;
    if !required_dependencies.is_empty() {
        return Err(format!(
            "This mod has {} required Modrinth dependencies that are not installed automatically yet (project IDs: {}). Nothing was installed. Install those dependencies first, then retry.",
            required_dependencies.len(),
            required_dependencies.join(", ")
        ));
    }

    let files = compatible_version["files"].as_array()
        .ok_or("The compatible Modrinth version has no file list.")?;
    let file = files.iter().find(|entry| entry["primary"] == true)
        .or_else(|| files.first())
        .ok_or("No downloadable file is available for this game version and loader")?;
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
    if !is_trusted_modrinth_download_url(download.url().as_str()) {
        return Err("Mod download redirected to an unapproved origin.".into());
    }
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
    if !is_jar_archive(&bytes) {
        return Err("Downloaded mod is not a valid ZIP/JAR archive; it was not installed.".into());
    }
    let expected = file["hashes"]["sha512"].as_str()
        .ok_or("Modrinth did not provide a SHA-512 hash; refusing an unverifiable download")?;
    if !is_sha512(expected) {
        return Err("Modrinth returned an invalid SHA-512 checksum; refusing the download.".into());
    }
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
    ensure_real_directory(&mods_dir)?;
    let destination = mods_dir.join(filename);
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.file_type().is_file() => {
            return Err(format!("{filename} is already installed; the existing file was preserved."));
        }
        Ok(_) => {
            return Err(format!("The destination for {filename} is not a regular file; it was preserved."));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect the destination for {filename}: {error}")),
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temp = mods_dir.join(format!(".{filename}.{}.{nonce}.download", std::process::id()));
    write_new_file(&temp, &bytes)?;
    if let Err(error) = fs::rename(&temp, &destination) {
        let _ = fs::remove_file(&temp);
        return Err(format!("Could not finish installing mod: {error}"));
    }
    Ok(format!("Installed {filename} to {}", mods_dir.display()))
}

#[tauri::command]
async fn install_vanilla_client(version_id: String) -> Result<String, String> {
    if !safe_version(&version_id) {
        return Err("Invalid Minecraft version identifier.".into());
    }

    let metadata = fetch_minecraft_version_details(version_id.clone()).await?;
    let client_download = &metadata["downloads"]["client"];
    let download_url = client_download["url"].as_str()
        .ok_or("Minecraft metadata has no client download URL.")?;
    let expected_sha1 = client_download["sha1"].as_str()
        .ok_or("Minecraft metadata has no client SHA-1 checksum.")?;
    let expected_size = client_download["size"].as_u64()
        .ok_or("Minecraft metadata has no valid client download size.")?;
    const MAX_CLIENT_JAR_BYTES: u64 = 256 * 1024 * 1024;
    if expected_size == 0 || expected_size > MAX_CLIENT_JAR_BYTES || !is_sha1(expected_sha1) {
        return Err("Minecraft client JAR metadata failed size or checksum validation.".into());
    }
    if !is_trusted_mojang_game_download_url(download_url) {
        return Err("Minecraft client download URL is not an approved Mojang HTTPS origin.".into());
    }

    let client = http_client()?;
    let mut response = client.get(download_url).send().await
        .map_err(|error| format!("Could not download Minecraft client JAR: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Minecraft client JAR download failed: {error}"))?;
    if response.content_length().is_some_and(|size| size != expected_size) {
        return Err("Minecraft client JAR response size does not match Mojang metadata.".into());
    }

    let mut bytes = Vec::with_capacity(expected_size as usize);
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Could not read Minecraft client JAR: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > MAX_CLIENT_JAR_BYTES as usize
            || bytes.len().saturating_add(chunk.len()) as u64 > expected_size
        {
            return Err("Minecraft client JAR exceeded its declared download size.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() as u64 != expected_size {
        return Err("Minecraft client JAR download was incomplete.".into());
    }
    let actual_sha1 = sha1_hex(&bytes);
    if !actual_sha1.eq_ignore_ascii_case(expected_sha1) {
        return Err("Minecraft client JAR failed Mojang's SHA-1 integrity check; nothing was installed.".into());
    }
    if !bytes.starts_with(b"PK\x03\x04") {
        return Err("Downloaded Minecraft client file is not a valid ZIP/JAR archive.".into());
    }

    let game_dir = PathBuf::from(get_game_directory()?);
    ensure_real_directory(&game_dir)?;
    let versions_dir = game_dir.join("versions");
    ensure_real_directory(&versions_dir)?;
    let destination = versions_dir.join(&version_id);
    match fs::symlink_metadata(&destination) {
        Ok(entry_metadata) if entry_metadata.file_type().is_dir() => {
            let existing_jar = destination.join(format!("{version_id}.jar"));
            let existing_json = destination.join(format!("{version_id}.json"));
            let jar_metadata = fs::symlink_metadata(&existing_jar)
                .map_err(|_| format!("Minecraft {version_id} already has an incomplete version directory; existing files were preserved."))?;
            let json_metadata = fs::symlink_metadata(&existing_json)
                .map_err(|_| format!("Minecraft {version_id} already has an incomplete version directory; existing files were preserved."))?;
            if !jar_metadata.file_type().is_file() || !json_metadata.file_type().is_file() {
                return Err("Existing Minecraft version files are not regular files; they were preserved.".into());
            }
            if jar_metadata.len() != expected_size || json_metadata.len() > 8 * 1024 * 1024 {
                return Err(format!("Existing Minecraft {version_id} files have unexpected sizes; they were preserved."));
            }
            let existing_jar_bytes = fs::read(&existing_jar)
                .map_err(|error| format!("Could not verify existing Minecraft client JAR: {error}"))?;
            let existing_json_bytes = fs::read(&existing_json)
                .map_err(|error| format!("Could not verify existing Minecraft version JSON: {error}"))?;
            let existing_metadata: Value = serde_json::from_slice(&existing_json_bytes)
                .map_err(|_| format!("Existing Minecraft {version_id} version JSON is invalid; it was preserved."))?;
            if existing_jar_bytes.len() as u64 == expected_size
                && sha1_hex(&existing_jar_bytes).eq_ignore_ascii_case(expected_sha1)
                && existing_jar_bytes.starts_with(b"PK\x03\x04")
                && existing_metadata == metadata
            {
                return Ok(format!("Minecraft {version_id} client JAR and version metadata are already installed and verified."));
            }
            return Err(format!("Existing Minecraft {version_id} installation failed integrity verification; all original files were preserved."));
        }
        Ok(_) => return Err("The target Minecraft version path is not a regular directory; it was preserved.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect Minecraft version directory: {error}")),
    }

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let staging = versions_dir.join(format!(".hyper-install-{}-{}-{nonce}", std::process::id(), version_id));
    fs::create_dir(&staging)
        .map_err(|error| format!("Could not create a staging directory for Minecraft {version_id}: {error}"))?;

    let metadata_bytes = match serde_json::to_vec_pretty(&metadata) {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("Could not encode Minecraft version metadata: {error}"));
        }
    };
    let jar_path = staging.join(format!("{version_id}.jar"));
    let json_path = staging.join(format!("{version_id}.json"));
    let write_result = write_new_file(&jar_path, &bytes)
        .and_then(|_| write_new_file(&json_path, &metadata_bytes));
    if let Err(error) = write_result {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Could not stage Minecraft {version_id}: {error}"));
    }

    if let Err(error) = fs::rename(&staging, &destination) {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Could not finalize Minecraft {version_id}; the original game directory was preserved: {error}"));
    }

    Ok(format!("Verified Minecraft {version_id} client JAR and version metadata installed to {}. Libraries, assets, natives, Java runtime provisioning, and launching are not installed yet.", destination.display()))
}

#[derive(Debug, Clone, Serialize)]
struct MinecraftPlatform {
    os: String,
    arch: String,
    os_version: String,
}

fn current_platform() -> Result<MinecraftPlatform, String> {
    let os = match env::consts::OS {
        "windows" => "windows",
        "macos" => "osx",
        "linux" => "linux",
        other => return Err(format!("Unsupported Minecraft library operating system: {other}")),
    }.to_string();
    let arch = match env::consts::ARCH {
        "x86_64" | "aarch64" => "64",
        "x86" | "i686" => "32",
        other => return Err(format!("Unsupported Minecraft library CPU architecture: {other}")),
    }.to_string();
    Ok(MinecraftPlatform { os, arch, os_version: detect_os_version() })
}

fn detect_os_version() -> String {
    #[cfg(target_os = "macos")]
    let command = Command::new("sw_vers").arg("-productVersion").output();
    #[cfg(target_os = "windows")]
    let command = Command::new("cmd").args(["/C", "ver"]).output();
    #[cfg(target_os = "linux")]
    let command = Command::new("uname").arg("-r").output();
    if let Ok(output) = command {
        if output.status.success() {
            let output_text = String::from_utf8_lossy(&output.stdout);
            let version: String = output_text.chars()
                .skip_while(|character| !character.is_ascii_digit())
                .take_while(|character| character.is_ascii_digit() || *character == '.')
                .collect();
            if !version.is_empty() { return version; }
        }
    }
    String::new()
}

fn minecraft_library_allowed(library: &Value, platform: &MinecraftPlatform) -> Result<bool, String> {
    let Some(rules) = library["rules"].as_array() else { return Ok(true); };
    if rules.is_empty() { return Ok(false); }
    let mut allowed = false;
    for rule in rules {
        if minecraft_rule_matches(rule, platform)? {
            allowed = match rule["action"].as_str() {
                Some("allow") => true,
                Some("disallow") => false,
                _ => return Err("Minecraft metadata contains an invalid library rule action.".into()),
            };
        }
    }
    Ok(allowed)
}

fn minecraft_rule_matches(rule: &Value, platform: &MinecraftPlatform) -> Result<bool, String> {
    if let Some(os) = rule.get("os") {
        if os["name"].as_str().is_some_and(|name| name != platform.os) { return Ok(false); }
        if let Some(pattern) = os["arch"].as_str() {
            if !simple_metadata_pattern_matches(pattern, &platform.arch)? { return Ok(false); }
        }
        if let Some(pattern) = os["version"].as_str() {
            if !simple_metadata_pattern_matches(pattern, &platform.os_version)? { return Ok(false); }
        }
    }
    if let Some(features) = rule["features"].as_object() {
        if features.values().any(|value| !value.is_boolean()) {
            return Err("Minecraft metadata contains an invalid feature rule.".into());
        }
        // HyPeR has not enabled any optional launcher feature flags yet.
        if features.values().any(|value| value.as_bool() == Some(true)) { return Ok(false); }
    }
    Ok(true)
}

// Supports anchored literal prefixes and simple contains patterns used by Mojang metadata.
// Unknown regular-expression operators fail closed rather than selecting the wrong native.
fn simple_metadata_pattern_matches(pattern: &str, value: &str) -> Result<bool, String> {
    let anchored = pattern.starts_with('^');
    let mut body = pattern.strip_prefix('^').unwrap_or(pattern);
    let exact = body.ends_with('$');
    if exact { body = &body[..body.len() - 1]; }
    let wildcard_prefix = body.ends_with(".*");
    if wildcard_prefix { body = &body[..body.len() - 2]; }
    let literal = body.replace("\\.", ".").replace("\\-", "-").replace("\\_", "_");
    if literal.chars().any(|ch| matches!(ch, '*' | '+' | '?' | '[' | ']' | '(' | ')' | '{' | '}' | '|')) {
        return Err("Unsupported platform version pattern.".into());
    }
    Ok(if exact { value == literal } else if anchored || wildcard_prefix {
        value.starts_with(&literal)
    } else {
        value.contains(&literal)
    })
}

fn selected_native_classifier(library: &Value, platform: &MinecraftPlatform) -> Result<Option<String>, String> {
    let Some(template) = library["natives"][platform.os.as_str()].as_str() else { return Ok(None); };
    let placeholder = "$".to_string() + "{arch}";
    let classifier = template.replace(&placeholder, &platform.arch);
    if classifier.is_empty() || classifier.contains('/') || classifier.contains('\\') {
        return Err("Minecraft metadata contains an invalid native classifier.".into());
    }
    if !library["downloads"]["classifiers"][classifier.as_str()].is_object() {
        return Err(format!("Minecraft metadata is missing native classifier {classifier}."));
    }
    Ok(Some(classifier))
}

fn validate_library_path(path: &str) -> Result<(), String> {
    if path.is_empty() || path.len() > 512 || path.starts_with('/') || path.contains('\\') {
        return Err("Unsafe Minecraft library destination path.".into());
    }
    if path.split('/').any(|part| part.is_empty() || part == "." || part == ".."
        || part.contains(':') || part.chars().any(char::is_control)) {
        return Err("Minecraft library path traversal was rejected.".into());
    }
    Ok(())
}

fn is_trusted_minecraft_library_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && matches!(url.host_str(),
                Some("libraries.minecraft.net")
                | Some("repo.maven.apache.org")
                | Some("repo1.maven.org"))
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn legacy_library_artifact(library: &Value, coordinate: &str) -> Result<Option<(String, String)>, String> {
    let parts: Vec<&str> = coordinate.split(':').collect();
    if !(parts.len() == 3 || parts.len() == 4)
        || parts.iter().any(|part| part.is_empty() || part.contains('/') || part.contains('\\')
            || *part == "." || *part == "..")
    {
        return Err(format!("Invalid Maven library coordinate: {coordinate}"));
    }
    let group = parts[0].replace('.', "/");
    if group.split('/').any(|part| part.is_empty()) {
        return Err(format!("Invalid Maven group in library coordinate: {coordinate}"));
    }
    let classifier = if parts.len() == 4 { format!("-{}", parts[3]) } else { String::new() };
    let path = format!("{}/{}/{}/{}-{}{}.jar", group, parts[1], parts[2], parts[1], parts[2], classifier);
    validate_library_path(&path)?;
    let base = library["url"].as_str().unwrap_or("https://libraries.minecraft.net/");
    let url = format!("{}/{}", base.trim_end_matches('/'), path);
    if !is_trusted_minecraft_library_url(&url) {
        return Err(format!("Unapproved Maven repository for library {coordinate}."));
    }
    Ok(Some((path, url)))
}

fn ensure_real_directory(path: &std::path::Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!("{} is not a real directory; it was preserved.", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|error| format!("Could not create {}: {error}", path.display()))?;
            let metadata = fs::symlink_metadata(path)
                .map_err(|error| format!("Could not verify {}: {error}", path.display()))?;
            if metadata.file_type().is_dir() {
                Ok(())
            } else {
                Err(format!("{} is not a real directory; it was preserved.", path.display()))
            }
        }
        Err(error) => Err(format!("Could not inspect {}: {error}", path.display())),
    }
}

fn write_new_file(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|error| format!("Could not create {}: {error}", path.display()))?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(format!("Could not write {}: {error}", path.display()));
    }
    Ok(())
}

fn sha1_hex(input: &[u8]) -> String {
    let mut message = input.to_vec();
    let bit_length = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_be_bytes());

    let mut state = [
        0x67452301_u32,
        0xEFCDAB89,
        0x98BADCFE,
        0x10325476,
        0xC3D2E1F0,
    ];

    for chunk in message.chunks_exact(64) {
        let mut words = [0_u32; 80];
        for (index, word) in chunk.chunks_exact(4).enumerate() {
            words[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for index in 16..80 {
            words[index] = (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16]).rotate_left(1);
        }

        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (index, word) in words.iter().enumerate() {
            let (function, constant) = match index {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temporary = a.rotate_left(5)
                .wrapping_add(function)
                .wrapping_add(e)
                .wrapping_add(constant)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temporary;
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
    }

    format!("{:08x}{:08x}{:08x}{:08x}{:08x}", state[0], state[1], state[2], state[3], state[4])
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

fn disabled_marker_exists(marker: &std::path::Path) -> Result<bool, String> {
    match fs::symlink_metadata(marker) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(true),
        Ok(_) => Err("A profile mod-selection marker is not a regular file; no changes were made.".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Could not inspect saved mod selection: {error}")),
    }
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
        let enabled = !disabled_marker_exists(&marker)?;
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
    let marker_exists = disabled_marker_exists(&marker)?;
    if enabled {
        if marker_exists {
            fs::remove_file(&marker)
                .map_err(|error| format!("Could not enable this mod for the profile: {error}"))?;
        }
    } else if !marker_exists {
        match OpenOptions::new().write(true).create_new(true).open(&marker) {
            Ok(_file) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if !disabled_marker_exists(&marker)? {
                    return Err("The profile mod-selection marker changed unexpectedly; no changes were made.".into());
                }
            }
            Err(error) => return Err(format!("Could not save this profile's mod selection: {error}")),
        }
    }

    Ok(format!("{} {filename} in this profile's saved mod selection. The shared JAR was not changed.", if enabled { "Enabled" } else { "Disabled" }))
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedServer {
    id: String,
    name: String,
    address: String,
}

fn server_store_path() -> Result<PathBuf, String> {
    let base = env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Roaming")))
        .ok_or("Could not locate the Windows application data directory")?;
    Ok(base.join("HyPeR Client").join("servers.json"))
}

fn safe_server_name(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 48
        && !trimmed.chars().any(|c| c.is_control())
}

fn valid_server_host(host: &str) -> bool {
    if host.parse::<Ipv4Addr>().is_ok() || host.parse::<Ipv6Addr>().is_ok() {
        return true;
    }
    if host.is_empty() || host.len() > 253 || host.starts_with('.') || host.ends_with('.') {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.as_bytes().first().is_some_and(|c| c.is_ascii_alphanumeric())
            && label.as_bytes().last().is_some_and(|c| c.is_ascii_alphanumeric())
            && label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    })
}

fn safe_server_address(value: &str) -> bool {
    if value.is_empty() || value.len() > 255
        || value.chars().any(|c| c.is_control() || c.is_whitespace())
        || value.contains("://")
        || value.chars().any(|c| matches!(c, '/' | '\\' | '@' | '?' | '#'))
    {
        return false;
    }

    if let Some(rest) = value.strip_prefix('[') {
        let Some((host, suffix)) = rest.split_once(']') else { return false; };
        if host.parse::<Ipv6Addr>().is_err() { return false; }
        return suffix.is_empty() || suffix.strip_prefix(':')
            .is_some_and(|port| valid_server_port(port));
    }

    // Accept a bare IPv6 address (for example, ::1) before parsing host:port.
    // IPv6 addresses with an explicit port must use brackets, such as [::1]:25565.
    if value.parse::<Ipv6Addr>().is_ok() {
        return true;
    }

    if let Some((host, port)) = value.split_once(':') {
        if !host.contains(':') {
            return valid_server_host(host) && valid_server_port(port);
        }
    }
    valid_server_host(value)
}

fn valid_server_port(value: &str) -> bool {
    value.parse::<u16>().is_ok_and(|port| port > 0)
}

fn read_saved_servers() -> Result<Vec<SavedServer>, String> {
    let path = server_store_path()?;
    if !path.exists() { return Ok(Vec::new()); }
    let metadata = fs::symlink_metadata(&path).map_err(|e| format!("Could not inspect saved servers: {e}"))?;
    if !metadata.file_type().is_file() {
        return Err("Saved server list is not a regular file; the original entry was preserved.".into());
    }
    if metadata.len() > 1024 * 1024 {
        return Err("Saved server list exceeds the 1 MB safety limit.".into());
    }
    let bytes = fs::read(&path).map_err(|e| format!("Could not read saved servers: {e}"))?;
    let servers: Vec<SavedServer> = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Saved server list is invalid; the original file was preserved: {e}"))?;
    let mut ids = std::collections::HashSet::new();
    for server in &servers {
        if !safe_profile_id(&server.id)
            || !safe_server_name(&server.name)
            || !safe_server_address(&server.address)
            || !ids.insert(server.id.clone())
        {
            return Err("Saved server list contains invalid or duplicate entries; the original file was preserved.".into());
        }
    }
    Ok(servers)
}

fn write_saved_servers(servers: &[SavedServer]) -> Result<(), String> {
    let path = server_store_path()?;
    let parent = path.parent().ok_or("Could not resolve saved server directory")?;
    fs::create_dir_all(parent).map_err(|e| format!("Could not create saved server directory: {e}"))?;
    let bytes = serde_json::to_vec_pretty(servers)
        .map_err(|e| format!("Could not encode saved servers: {e}"))?;
    if bytes.len() > 1024 * 1024 {
        return Err("Saved server list exceeds the 1 MB safety limit.".into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temporary = parent.join(format!("servers.{}.{nonce}.tmp", std::process::id()));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)
        .map_err(|e| format!("Could not create a temporary server-list file: {e}"))?;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not write saved servers: {error}"));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary, &path) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not safely replace the saved server list: {error}"));
    }
    Ok(())
}

#[tauri::command]
fn list_servers() -> Result<Value, String> {
    let servers = read_saved_servers()?;
    serde_json::to_value(servers).map_err(|e| format!("Could not encode server list: {e}"))
}

#[tauri::command]
fn save_server(name: String, address: String) -> Result<Value, String> {
    let name = name.trim().to_string();
    let address = address.trim().to_string();
    if !safe_server_name(&name) {
        return Err("Server name must contain 1–48 visible characters.".into());
    }
    if !safe_server_address(&address) {
        return Err("Enter a valid server address, such as play.example.com or play.example.com:25565.".into());
    }
    let mut servers = read_saved_servers()?;
    if servers.iter().any(|server| server.address.eq_ignore_ascii_case(&address)) {
        return Err("That server address is already saved.".into());
    }
    if servers.len() >= 100 {
        return Err("A maximum of 100 servers can be saved.".into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let server = SavedServer {
        id: format!("srv-{}-{nonce}", std::process::id()),
        name,
        address,
    };
    servers.push(server.clone());
    write_saved_servers(&servers)?;
    serde_json::to_value(server).map_err(|e| format!("Could not encode saved server: {e}"))
}

#[tauri::command]
fn delete_server(server_id: String) -> Result<String, String> {
    if !safe_profile_id(&server_id) {
        return Err("Invalid server identifier.".into());
    }
    let mut servers = read_saved_servers()?;
    let previous = servers.len();
    servers.retain(|server| server.id != server_id);
    if servers.len() == previous {
        return Err("The selected saved server was not found.".into());
    }
    write_saved_servers(&servers)?;
    Ok("Saved server removed.".into())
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

fn modrinth_required_dependencies(version: &Value) -> Result<Vec<String>, String> {
    let Some(dependencies) = version["dependencies"].as_array() else {
        return Ok(Vec::new());
    };

    let mut required = Vec::new();
    for dependency in dependencies {
        let dependency_type = dependency["dependency_type"].as_str()
            .ok_or("Modrinth returned a dependency without a dependency type.")?;
        if dependency_type != "required" {
            continue;
        }

        let project_id = dependency["project_id"].as_str()
            .filter(|value| !value.is_empty() && value.len() <= 64
                && value.chars().all(|character| character.is_ascii_alphanumeric() || character == '-'))
            .ok_or("Modrinth returned a required dependency without a valid project ID.")?;

        if !required.iter().any(|existing| existing == project_id) {
            required.push(project_id.to_string());
        }
    }

    Ok(required)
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

fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_sha512(value: &str) -> bool {
    value.len() == 128 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_jar_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

fn is_trusted_mojang_metadata_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some("piston-meta.mojang.com")
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn is_trusted_mojang_game_download_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && matches!(url.host_str(), Some("launcher.mojang.com") | Some("piston-data.mojang.com"))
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


async fn read_json_limited(
    mut response: reqwest::Response,
    maximum_bytes: usize,
    source: &str,
) -> Result<Value, String> {
    if response.content_length().is_some_and(|length| length > maximum_bytes as u64) {
        return Err(format!("{source} exceeds the {} MB safety limit.", maximum_bytes / (1024 * 1024)));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Could not read {source}: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > maximum_bytes {
            return Err(format!("{source} exceeds the {} MB safety limit.", maximum_bytes / (1024 * 1024)));
        }
        bytes.extend_from_slice(&chunk);
    }

    serde_json::from_slice(&bytes)
        .map_err(|error| format!("{source} contains invalid JSON: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{is_jar_archive, is_sha1, is_sha512, is_trusted_mojang_game_download_url, is_trusted_mojang_metadata_url, is_trusted_mojang_runtime_index_url, is_trusted_modrinth_download_url, native_directory_matches, parse_java_major, replace_launch_placeholders, required_java_major, safe_mod_filename, safe_profile_id, safe_version, sha1_hex, split_legacy_minecraft_arguments, validate_native_archive_entry, write_new_file};

    #[test]
    fn identifies_only_required_modrinth_dependencies_and_rejects_invalid_ids() {
        use super::modrinth_required_dependencies;

        let version = serde_json::json!({
            "dependencies": [
                {"dependency_type": "required", "project_id": "library-one"},
                {"dependency_type": "optional", "project_id": "optional-one"},
                {"dependency_type": "incompatible", "project_id": "conflict-one"},
                {"dependency_type": "required", "project_id": "library-one"},
                {"dependency_type": "required", "project_id": "library-two"}
            ]
        });
        assert_eq!(
            modrinth_required_dependencies(&version).unwrap(),
            vec!["library-one".to_string(), "library-two".to_string()]
        );

        let invalid = serde_json::json!({
            "dependencies": [
                {"dependency_type": "required", "project_id": "../escape"}
            ]
        });
        assert!(modrinth_required_dependencies(&invalid).is_err());

        let malformed = serde_json::json!({
            "dependencies": [
                {"project_id": "missing-type"}
            ]
        });
        assert!(modrinth_required_dependencies(&malformed).is_err());

        assert!(modrinth_required_dependencies(&serde_json::json!({})).unwrap().is_empty());
    }

    #[test]
    fn validates_modrinth_sha512_and_jar_archive_signatures() {
        assert!(is_sha512(&"a".repeat(128)));
        assert!(!is_sha512(&"a".repeat(127)));
        assert!(!is_sha512(&"g".repeat(128)));
        assert!(is_jar_archive(b"PK\x03\x04mod archive"));
        assert!(!is_jar_archive(b"not a jar"));
        assert!(!is_jar_archive(b""));
    }

    #[test]
    fn resolves_library_rules_and_rejects_unsafe_paths() {
        use super::{minecraft_library_allowed, simple_metadata_pattern_matches, validate_library_path, MinecraftPlatform};
        let platform = MinecraftPlatform { os: "windows".into(), arch: "64".into(), os_version: "10.0.22631".into() };
        assert!(minecraft_library_allowed(&serde_json::json!({"rules":[{"action":"allow","os":{"name":"windows"}}]}), &platform).unwrap());
        assert!(!minecraft_library_allowed(&serde_json::json!({"rules":[{"action":"allow","os":{"name":"linux"}}]}), &platform).unwrap());
        assert!(simple_metadata_pattern_matches("^10\\.", "10.0.22631").unwrap());
        assert!(!simple_metadata_pattern_matches("^11\\.", "10.0.22631").unwrap());
        assert!(simple_metadata_pattern_matches("^10\\..*", "10.15.7").unwrap());
        assert!(simple_metadata_pattern_matches("x86_64", "x86_64").unwrap());
        assert!(simple_metadata_pattern_matches("^10\\.$", "10.").unwrap());
        assert!(simple_metadata_pattern_matches("^10\\.", "10.0").unwrap());
        assert!(validate_library_path("org/example/library/1.0/library-1.0.jar").is_ok());
        for path in ["../escape.jar", "/absolute.jar", "org/../../escape.jar", "org\\\\escape.jar", "C:/escape.jar"] {
            assert!(validate_library_path(path).is_err(), "unsafe path accepted: {path}");
        }
    }

    #[test]
    fn validates_minecraft_library_download_origins() {
        use super::is_trusted_minecraft_library_url;
        assert!(is_trusted_minecraft_library_url("https://libraries.minecraft.net/org/example.jar"));
        assert!(is_trusted_minecraft_library_url("https://repo.maven.apache.org/maven2/org/example.jar"));
        assert!(!is_trusted_minecraft_library_url("http://libraries.minecraft.net/example.jar"));
        assert!(!is_trusted_minecraft_library_url("https://libraries.minecraft.net.evil.example/example.jar"));
        assert!(!is_trusted_minecraft_library_url("https://evil.example/example.jar"));
    }

    #[test]
    fn profile_mod_selection_markers_must_be_regular_files() {
        use super::disabled_marker_exists;
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("hyper-marker-test-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&root).unwrap();

        let marker = root.join("example.jar.disabled");
        assert!(!disabled_marker_exists(&marker).unwrap());

        fs::write(&marker, []).unwrap();
        assert!(disabled_marker_exists(&marker).unwrap());

        fs::remove_file(&marker).unwrap();
        fs::create_dir(&marker).unwrap();
        assert!(disabled_marker_exists(&marker).is_err());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn validates_server_names_and_addresses() {
        use super::{safe_server_address, safe_server_name};
        for name in ["Hypixel", "My Survival Server", "PvP #1"] {
            assert!(safe_server_name(name), "expected {name:?} to be accepted");
        }
        for name in ["", "   "] {
            assert!(!safe_server_name(name), "expected {name:?} to be rejected");
        }
        let oversized_name = "x".repeat(49);
        assert!(!safe_server_name(&oversized_name));
        assert!(!safe_server_name(&format!("bad{}name", char::from(10))));
        for address in ["play.example.com", "play.example.com:25565", "127.0.0.1:25565", "[2001:db8::1]:25565", "::1"] {
            assert!(safe_server_address(address), "expected {address:?} to be accepted");
        }
        for address in ["", "https://example.com", "example.com/path", "example.com:0", "example.com:65536", "-bad.example", "bad..example", "example.com:abc", "user@example.com"] {
            assert!(!safe_server_address(address), "expected {address:?} to be rejected");
        }
    }

    #[test]
    fn validates_official_mojang_metadata_and_download_origins() {
        assert!(is_trusted_mojang_metadata_url("https://piston-meta.mojang.com/v1/packages/example.json"));
        assert!(!is_trusted_mojang_metadata_url("http://piston-meta.mojang.com/example.json"));
        assert!(!is_trusted_mojang_metadata_url("https://piston-meta.mojang.com.evil.example/example.json"));
        assert!(!is_trusted_mojang_metadata_url("https://evil.example/piston-meta.mojang.com/example.json"));
        assert!(is_trusted_mojang_game_download_url("https://launcher.mojang.com/v1/objects/example/client.jar"));
        assert!(is_trusted_mojang_game_download_url("https://piston-data.mojang.com/v1/objects/example/client.jar"));
        assert!(!is_trusted_mojang_game_download_url("https://piston-meta.mojang.com/client.jar"));
        assert!(!is_trusted_mojang_game_download_url("https://launcher.mojang.com.evil.example/client.jar"));
    }

    #[test]
    fn sha1_implementation_matches_standard_test_vectors() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(sha1_hex(b"The quick brown fox jumps over the lazy dog"), "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");
    }

    #[test]
    fn validates_minecraft_client_sha1_checksums() {
        assert!(is_sha1("0123456789abcdef0123456789ABCDEF01234567"));
        assert!(!is_sha1("0123456789abcdef"));
        assert!(!is_sha1("0123456789abcdef0123456789abcdef0123456g"));
        assert!(!is_sha1(""));
    }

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
    fn accepts_only_the_official_mojang_java_runtime_index_origin() {
        assert!(is_trusted_mojang_runtime_index_url("https://launchermeta.mojang.com/v1/products/java-runtime/example/all.json"));
        assert!(!is_trusted_mojang_runtime_index_url("http://launchermeta.mojang.com/v1/products/java-runtime/example/all.json"));
        assert!(!is_trusted_mojang_runtime_index_url("https://launchermeta.mojang.com.evil.example/runtime.json"));
        assert!(!is_trusted_mojang_runtime_index_url("https://evil.example/launchermeta.mojang.com/runtime.json"));
    }

    #[test]
    fn native_archive_entry_paths_reject_traversal_and_absolute_paths() {
        for path in ["../outside.dll", "folder/../../outside.dll", "/root.dll", "C:/windows.dll", "folder\\..\\outside.dll", "folder//file.dll", "folder/./file.dll"] {
            assert!(validate_native_archive_entry(path).is_err(), "expected {path:?} to be rejected");
        }
        for path in ["lwjgl.dll", "org/lwjgl/lwjgl.dll", "META-INF/INDEX.LIST", "native/"] {
            assert!(validate_native_archive_entry(path).is_ok(), "expected {path:?} to be accepted");
        }
    }

    #[test]
    fn parses_legacy_minecraft_arguments_without_shell_expansion() {
        let arguments = split_legacy_minecraft_arguments(r#"--username "${auth_player_name}" --version 1.8.9 --gameDir "C:\\Games\\Minecraft""#).unwrap();
        assert_eq!(arguments, vec![
            "--username",
            "${auth_player_name}",
            "--version",
            "1.8.9",
            "--gameDir",
            "C:\\Games\\Minecraft"
        ]);
        assert!(split_legacy_minecraft_arguments(r#"--username "unterminated"#).is_err());
    }

    #[test]
    fn replaces_only_known_minecraft_launch_placeholders() {
        let replacements = std::collections::HashMap::from([
            ("version_name".to_string(), "1.21.4".to_string()),
            ("game_directory".to_string(), "C:\\Games\\.minecraft".to_string()),
        ]);
        assert_eq!(
            replace_launch_placeholders("--version ${version_name} --gameDir ${game_directory} --username ${auth_player_name}", &replacements),
            "--version 1.21.4 --gameDir C:\\Games\\.minecraft --username ${auth_player_name}"
        );
    }

    #[test]
    fn native_directory_manifest_detects_modified_files() {
        let root = std::env::temp_dir().join(format!(
            "hyper-native-manifest-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let file_bytes = b"native-library-test";
        write_new_file(&root.join("native.dll"), file_bytes).unwrap();
        let manifest = serde_json::json!({
            "archive_fingerprint": "expected-fingerprint",
            "files": [{
                "path": "native.dll",
                "size": file_bytes.len(),
                "sha1": sha1_hex(file_bytes)
            }]
        });
        let manifest_bytes = serde_json::to_vec(&manifest).unwrap();
        write_new_file(&root.join(".hyper-native-manifest.json"), &manifest_bytes).unwrap();
        assert!(native_directory_matches(&root, "expected-fingerprint").unwrap());
        std::fs::write(root.join("native.dll"), b"modified").unwrap();
        assert!(!native_directory_matches(&root, "expected-fingerprint").unwrap());
        std::fs::remove_dir_all(&root).unwrap();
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
