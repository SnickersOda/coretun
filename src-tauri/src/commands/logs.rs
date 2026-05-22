use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_logs(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let logs = state.logs.read();
    Ok(logs.clone())
}

#[tauri::command]
pub fn clear_logs(state: State<'_, AppState>) -> Result<(), String> {
    let mut logs = state.logs.write();
    logs.clear();
    Ok(())
}
