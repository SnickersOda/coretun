use crate::core::geo::{download_geodata as download_geodata_impl, get_geodata_info as get_geodata_info_impl, GeoDataInfo};
use crate::core::xray::{download_xray_core as download_xray_core_impl, get_xray_version as get_xray_version_impl};
use crate::state::AppState;
use tauri::{Manager, State};

#[tauri::command]
pub async fn download_xray_core(state: State<'_, AppState>) -> Result<String, String> {
    state.add_log("Downloading Xray core...".to_string());
    
    let app_data_dir = state
        .app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    tokio::fs::create_dir_all(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    
    let exe_path = download_xray_core_impl(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to download xray: {}", e))?;
    
    state.add_log("Xray core downloaded successfully".to_string());
    
    Ok(exe_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn get_xray_version(state: State<'_, AppState>) -> Result<String, String> {
    let app_data_dir = state
        .app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let exe_name = if cfg!(target_os = "windows") {
        "xray.exe"
    } else {
        "xray"
    };
    
    let xray_path = app_data_dir.join("xray").join(exe_name);
    
    if !xray_path.exists() {
        return Ok("Not installed".to_string());
    }
    
    get_xray_version_impl(&xray_path)
        .await
        .map_err(|e| format!("Failed to get version: {}", e))
}

#[tauri::command]
pub async fn download_geodata(state: State<'_, AppState>) -> Result<(), String> {
    state.add_log("Downloading GeoData...".to_string());
    
    let app_data_dir = state
        .app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    tokio::fs::create_dir_all(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    
    download_geodata_impl(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to download geodata: {}", e))?;
    
    state.add_log("GeoData downloaded successfully".to_string());
    
    Ok(())
}

#[tauri::command]
pub async fn get_geodata_info(state: State<'_, AppState>) -> Result<GeoDataInfo, String> {
    let app_data_dir = state
        .app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    get_geodata_info_impl(&app_data_dir)
        .await
        .map_err(|e| format!("Failed to get geodata info: {}", e))
}
