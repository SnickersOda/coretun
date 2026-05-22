use crate::models::*;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let settings = state.settings.read();
    Ok(settings.clone())
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    let mut app_settings = state.settings.write();
    *app_settings = settings;
    
    state.add_log("Settings saved".to_string());
    
    Ok(())
}
