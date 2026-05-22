use crate::core::config_builder::get_routing_presets;
use crate::models::*;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_routing_rules(state: State<'_, AppState>) -> Result<Vec<RoutingRule>, String> {
    let rules = state.routing_rules.read();
    Ok(rules.clone())
}

#[tauri::command]
pub fn save_routing_rules(
    state: State<'_, AppState>,
    rules: Vec<RoutingRule>,
) -> Result<(), String> {
    let mut routing_rules = state.routing_rules.write();
    *routing_rules = rules;
    
    state.add_log("Routing rules saved".to_string());
    
    Ok(())
}

#[tauri::command]
pub fn get_routing_presets_cmd() -> Result<Vec<(String, Vec<RoutingRule>)>, String> {
    Ok(get_routing_presets())
}
