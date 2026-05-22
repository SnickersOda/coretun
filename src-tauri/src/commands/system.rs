use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub fn set_system_proxy(
    state: State<'_, AppState>,
    http_port: u16,
) -> Result<(), String> {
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
        
        let proxy_server = format!("127.0.0.1:{}", http_port);
        internet_settings
            .set_value("ProxyServer", &proxy_server)
            .map_err(|e| format!("Failed to set proxy server: {}", e))?;
        
        state.add_log("System proxy enabled".to_string());
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        state.add_log("System proxy not implemented for this platform".to_string());
    }
    
    Ok(())
}

#[tauri::command]
pub fn clear_system_proxy(state: State<'_, AppState>) -> Result<(), String> {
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
        
        state.add_log("System proxy disabled".to_string());
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        state.add_log("System proxy not implemented for this platform".to_string());
    }
    
    Ok(())
}

#[tauri::command]
pub fn check_admin_privileges() -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        // Simple check - in production, use proper Windows API
        Ok(false)
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        Ok(false)
    }
}
