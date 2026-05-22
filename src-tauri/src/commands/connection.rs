use crate::core::config_builder::build_xray_config;
use crate::core::xray::{start_xray, stop_xray};
use crate::models::*;
use crate::state::AppState;
use std::path::PathBuf;
use tauri::{Manager, State};

#[tauri::command]
pub async fn connect_node(
    state: State<'_, AppState>,
    node_id: String,
    mode: ProxyMode,
) -> Result<(), String> {
    state.add_log(format!("Connecting to node: {}", node_id));
    
    // Get node
    let node = {
        let nodes = state.nodes.read();
        nodes
            .iter()
            .find(|n| n.id == node_id)
            .cloned()
            .ok_or_else(|| "Node not found".to_string())?
    };
    
    // Get settings and routing rules
    let settings = state.settings.read().clone();
    let routing_rules = state.routing_rules.read().clone();
    
    // Build xray config
    let config = build_xray_config(&node, &settings, &routing_rules, &mode)
        .map_err(|e| format!("Failed to build config: {}", e))?;
    
    // Save config to file
    let app_data_dir = state
        .app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    tokio::fs::create_dir_all(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    
    let config_path = app_data_dir.join("config.json");
    let config_str = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    
    tokio::fs::write(&config_path, config_str)
        .await
        .map_err(|e| format!("Failed to write config: {}", e))?;
    
    // Stop existing xray process
    {
        let mut process = state.xray_process.write();
        if let Some(mut child) = process.take() {
            let _ = stop_xray(&mut child);
        }
    }
    
    // Get xray executable path
    let xray_path = get_xray_path(&app_data_dir)?;
    
    // Start xray
    let child = start_xray(&xray_path, &config_path)
        .map_err(|e| format!("Failed to start xray: {}", e))?;
    
    // Save process
    {
        let mut process = state.xray_process.write();
        *process = Some(child);
    }
    
    // Update connection status
    {
        let mut status = state.connection_status.write();
        status.connected = true;
        status.node_id = Some(node_id.clone());
        status.node_name = Some(node.name.clone());
        status.mode = mode.clone();
        status.connected_at = Some(chrono::Utc::now());
        status.uptime = 0;
    }
    
    // Set system proxy if needed
    if settings.proxy.use_system_proxy && matches!(mode, ProxyMode::System) {
        set_system_proxy_internal(&settings)?;
        // Notify system about proxy change
        notify_proxy_change()?;
    }
    
    state.add_log(format!("Connected to: {}", node.name));
    
    Ok(())
}

#[tauri::command]
pub async fn disconnect(state: State<'_, AppState>) -> Result<(), String> {
    state.add_log("Disconnecting...".to_string());
    
    // Stop xray process
    {
        let mut process = state.xray_process.write();
        if let Some(mut child) = process.take() {
            stop_xray(&mut child).map_err(|e| format!("Failed to stop xray: {}", e))?;
        }
    }
    
    // Clear system proxy
    let (mode, use_system_proxy) = {
        let status = state.connection_status.read();
        let settings = state.settings.read();
        (status.mode.clone(), settings.proxy.use_system_proxy)
    };
    
    if use_system_proxy && matches!(mode, ProxyMode::System) {
        clear_system_proxy_internal()?;
        // Notify system about proxy change
        notify_proxy_change()?;
    }
    
    // Update connection status
    {
        let mut status = state.connection_status.write();
        status.connected = false;
        status.node_id = None;
        status.node_name = None;
        status.connected_at = None;
        status.uptime = 0;
    }
    
    state.add_log("Disconnected".to_string());
    
    Ok(())
}

#[tauri::command]
pub fn get_connection_status(state: State<'_, AppState>) -> Result<ConnectionStatus, String> {
    let mut status = state.connection_status.read().clone();
    
    // Update uptime
    if let Some(connected_at) = status.connected_at {
        let now = chrono::Utc::now();
        status.uptime = (now - connected_at).num_seconds() as u64;
    }
    
    Ok(status)
}

#[tauri::command]
pub fn get_traffic_stats(state: State<'_, AppState>) -> Result<TrafficStats, String> {
    let stats = state.traffic_stats.read();
    Ok(stats.clone())
}

#[tauri::command]
pub async fn get_my_ip() -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to build client: {}", e))?;
    
    // Try ip-api.com first (no rate limit for non-commercial use)
    match client
        .get("http://ip-api.com/json/")
        .send()
        .await
    {
        Ok(response) => {
            if let Ok(text) = response.text().await {
                if !text.is_empty() && !text.contains("<!DOCTYPE") {
                    if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                        // Convert ip-api.com format to ipapi.co format
                        let converted = serde_json::json!({
                            "ip": data["query"],
                            "city": data["city"],
                            "country_name": data["country"],
                            "country_code": data["countryCode"]
                        });
                        return Ok(converted);
                    }
                }
            }
        }
        Err(_) => {}
    }
    
    // Fallback to ifconfig.me
    match client
        .get("https://ifconfig.me/all.json")
        .send()
        .await
    {
        Ok(response) => {
            if let Ok(text) = response.text().await {
                if !text.is_empty() && !text.contains("<!DOCTYPE") {
                    if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                        let converted = serde_json::json!({
                            "ip": data["ip_addr"],
                            "city": "Unknown",
                            "country_name": "Unknown",
                            "country_code": "XX"
                        });
                        return Ok(converted);
                    }
                }
            }
        }
        Err(_) => {}
    }
    
    Err("Failed to get IP from all services".to_string())
}

fn get_xray_path(app_data_dir: &PathBuf) -> Result<PathBuf, String> {
    let exe_name = if cfg!(target_os = "windows") {
        "xray.exe"
    } else {
        "xray"
    };
    
    let xray_path = app_data_dir.join("xray").join(exe_name);
    
    if !xray_path.exists() {
        return Err("Xray core not found. Please download it first.".to_string());
    }
    
    Ok(xray_path)
}

fn set_system_proxy_internal(settings: &Settings) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let internet_settings = hkcu
            .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings", KEY_WRITE)
            .map_err(|e| format!("Failed to open registry: {}", e))?;
        
        internet_settings
            .set_value("ProxyEnable", &1u32)
            .map_err(|e| format!("Failed to enable proxy: {}", e))?;
        
        let proxy_server = format!("127.0.0.1:{}", settings.proxy.http_port);
        internet_settings
            .set_value("ProxyServer", &proxy_server)
            .map_err(|e| format!("Failed to set proxy server: {}", e))?;
    }
    
    Ok(())
}

fn clear_system_proxy_internal() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let internet_settings = hkcu
            .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings", KEY_WRITE)
            .map_err(|e| format!("Failed to open registry: {}", e))?;
        
        internet_settings
            .set_value("ProxyEnable", &0u32)
            .map_err(|e| format!("Failed to disable proxy: {}", e))?;
    }
    
    Ok(())
}

fn notify_proxy_change() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::ptr;
        use winapi::um::wininet::{InternetSetOptionW, INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_OPTION_REFRESH};
        
        unsafe {
            // Notify that settings have changed
            InternetSetOptionW(
                ptr::null_mut(),
                INTERNET_OPTION_SETTINGS_CHANGED,
                ptr::null_mut(),
                0,
            );
            
            // Refresh settings
            InternetSetOptionW(
                ptr::null_mut(),
                INTERNET_OPTION_REFRESH,
                ptr::null_mut(),
                0,
            );
        }
    }
    
    Ok(())
}
