use anyhow::Result;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const XRAY_REPO: &str = "XTLS/Xray-core";

pub async fn download_xray_core(data_dir: &PathBuf) -> Result<PathBuf> {
    let client = reqwest::Client::new();
    
    // Get latest release
    let release_url = format!("https://api.github.com/repos/{}/releases/latest", XRAY_REPO);
    let response = client
        .get(&release_url)
        .header("User-Agent", "ProxyVPN-Desktop")
        .send()
        .await?;
    
    let release: serde_json::Value = response.json().await?;
    let tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No tag found"))?;
    
    // Determine platform
    let (os, arch, ext) = if cfg!(target_os = "windows") {
        if cfg!(target_arch = "x86_64") {
            ("windows", "64", "zip")
        } else {
            ("windows", "32", "zip")
        }
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            ("macos", "arm64-v8a", "zip")
        } else {
            ("macos", "64", "zip")
        }
    } else {
        if cfg!(target_arch = "x86_64") {
            ("linux", "64", "zip")
        } else if cfg!(target_arch = "aarch64") {
            ("linux", "arm64-v8a", "zip")
        } else {
            ("linux", "32", "zip")
        }
    };
    
    let filename = format!("Xray-{}-{}.{}", os, arch, ext);
    let download_url = format!(
        "https://github.com/{}/releases/download/{}/{}",
        XRAY_REPO, tag, filename
    );
    
    // Download
    let response = client.get(&download_url).send().await?;
    let bytes = response.bytes().await?;
    
    // Save to temp file
    let temp_path = data_dir.join(&filename);
    tokio::fs::write(&temp_path, bytes).await?;
    
    // Extract
    let extract_dir = data_dir.join("xray");
    tokio::fs::create_dir_all(&extract_dir).await?;
    
    extract_zip(&temp_path, &extract_dir)?;
    
    // Clean up
    tokio::fs::remove_file(&temp_path).await?;
    
    // Get executable path
    let exe_name = if cfg!(target_os = "windows") {
        "xray.exe"
    } else {
        "xray"
    };
    
    let exe_path = extract_dir.join(exe_name);
    
    // Make executable on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = tokio::fs::metadata(&exe_path).await?.permissions();
        perms.set_mode(0o755);
        tokio::fs::set_permissions(&exe_path, perms).await?;
    }
    
    Ok(exe_path)
}

fn extract_zip(zip_path: &PathBuf, extract_dir: &PathBuf) -> Result<()> {
    let file = std::fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = extract_dir.join(file.name());
        
        if file.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(p) = outpath.parent() {
                std::fs::create_dir_all(p)?;
            }
            let mut outfile = std::fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }
    
    Ok(())
}

pub fn start_xray(exe_path: &PathBuf, config_path: &PathBuf) -> Result<Child> {
    let child = Command::new(exe_path)
        .arg("run")
        .arg("-c")
        .arg(config_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    
    Ok(child)
}

pub fn stop_xray(child: &mut Child) -> Result<()> {
    child.kill()?;
    Ok(())
}

pub async fn get_xray_version(exe_path: &PathBuf) -> Result<String> {
    let output = Command::new(exe_path).arg("version").output()?;
    
    let version_str = String::from_utf8_lossy(&output.stdout);
    let version = version_str
        .lines()
        .next()
        .unwrap_or("Unknown")
        .to_string();
    
    Ok(version)
}
