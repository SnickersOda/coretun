use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const GEODATA_REPO: &str = "Loyalsoldier/v2ray-rules-dat";
const GEOIP_FILE: &str = "geoip.dat";
const GEOSITE_FILE: &str = "geosite.dat";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoDataInfo {
    pub geoip_exists: bool,
    pub geosite_exists: bool,
    pub geoip_size: Option<u64>,
    pub geosite_size: Option<u64>,
    pub last_updated: Option<String>,
}

pub async fn download_geodata(data_dir: &PathBuf) -> Result<()> {
    let client = reqwest::Client::new();
    
    // Get latest release
    let release_url = format!("https://api.github.com/repos/{}/releases/latest", GEODATA_REPO);
    let response = client
        .get(&release_url)
        .header("User-Agent", "ProxyVPN-Desktop")
        .send()
        .await?;
    
    let release: serde_json::Value = response.json().await?;
    let assets = release["assets"].as_array().ok_or_else(|| anyhow::anyhow!("No assets found"))?;
    
    // Download geoip.dat
    if let Some(geoip_asset) = assets.iter().find(|a| a["name"].as_str() == Some(GEOIP_FILE)) {
        let download_url = geoip_asset["browser_download_url"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No download URL"))?;
        
        let geoip_path = data_dir.join(GEOIP_FILE);
        download_file(&client, download_url, &geoip_path).await?;
    }
    
    // Download geosite.dat
    if let Some(geosite_asset) = assets.iter().find(|a| a["name"].as_str() == Some(GEOSITE_FILE)) {
        let download_url = geosite_asset["browser_download_url"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No download URL"))?;
        
        let geosite_path = data_dir.join(GEOSITE_FILE);
        download_file(&client, download_url, &geosite_path).await?;
    }
    
    Ok(())
}

async fn download_file(client: &reqwest::Client, url: &str, path: &PathBuf) -> Result<()> {
    let response = client.get(url).send().await?;
    let bytes = response.bytes().await?;
    tokio::fs::write(path, bytes).await?;
    Ok(())
}

pub async fn get_geodata_info(data_dir: &PathBuf) -> Result<GeoDataInfo> {
    let geoip_path = data_dir.join(GEOIP_FILE);
    let geosite_path = data_dir.join(GEOSITE_FILE);
    
    let geoip_exists = geoip_path.exists();
    let geosite_exists = geosite_path.exists();
    
    let geoip_size = if geoip_exists {
        tokio::fs::metadata(&geoip_path).await.ok().map(|m| m.len())
    } else {
        None
    };
    
    let geosite_size = if geosite_exists {
        tokio::fs::metadata(&geosite_path).await.ok().map(|m| m.len())
    } else {
        None
    };
    
    Ok(GeoDataInfo {
        geoip_exists,
        geosite_exists,
        geoip_size,
        geosite_size,
        last_updated: None,
    })
}

pub async fn get_country_by_ip(ip: &str) -> Result<(String, String)> {
    let client = reqwest::Client::new();
    let url = format!("http://ip-api.com/json/{}?fields=country,countryCode", ip);
    
    let response = client.get(&url).send().await?;
    let data: serde_json::Value = response.json().await?;
    
    let country = data["country"].as_str().unwrap_or("Unknown").to_string();
    let country_code = data["countryCode"].as_str().unwrap_or("XX").to_string();
    
    Ok((country, country_code))
}
