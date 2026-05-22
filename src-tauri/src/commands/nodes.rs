use crate::core::geo::get_country_by_ip;
use crate::core::latency::test_latency;
use crate::core::parsers::parse_uri;
use crate::models::*;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_nodes(state: State<'_, AppState>) -> Result<Vec<ProxyNode>, String> {
    let nodes = state.nodes.read();
    Ok(nodes.clone())
}

#[tauri::command]
pub async fn test_node_latency(
    state: State<'_, AppState>,
    node_id: String,
    timeout_ms: u64,
) -> Result<u32, String> {
    let node = {
        let nodes = state.nodes.read();
        nodes
            .iter()
            .find(|n| n.id == node_id)
            .cloned()
            .ok_or_else(|| "Node not found".to_string())?
    };
    
    let latency = test_latency(&node.protocol, timeout_ms)
        .await
        .map_err(|e| e.to_string())?;
    
    // Update node latency
    {
        let mut nodes = state.nodes.write();
        if let Some(n) = nodes.iter_mut().find(|n| n.id == node_id) {
            n.latency = Some(latency);
        }
    }
    
    Ok(latency)
}

#[tauri::command]
pub async fn test_all_nodes(
    state: State<'_, AppState>,
    timeout_ms: u64,
) -> Result<Vec<(String, Result<u32, String>)>, String> {
    let nodes = {
        let nodes = state.nodes.read();
        nodes.clone()
    };
    
    let mut results = Vec::new();
    
    for node in nodes {
        let result = test_latency(&node.protocol, timeout_ms)
            .await
            .map_err(|e| e.to_string());
        
        if let Ok(latency) = result {
            // Update node latency
            let mut all_nodes = state.nodes.write();
            if let Some(n) = all_nodes.iter_mut().find(|n| n.id == node.id) {
                n.latency = Some(latency);
            }
            results.push((node.id, Ok(latency)));
        } else {
            results.push((node.id, result));
        }
    }
    
    Ok(results)
}

#[tauri::command]
pub async fn add_manual_node(
    state: State<'_, AppState>,
    uri: String,
) -> Result<ProxyNode, String> {
    let node = parse_uri(&uri).ok_or_else(|| "Failed to parse node URI".to_string())?;
    
    // Try to get country info
    let (server, _) = match &node.protocol {
        ProxyProtocol::Vless { server, .. } => (server.clone(), 0),
        ProxyProtocol::Vmess { server, .. } => (server.clone(), 0),
        ProxyProtocol::Trojan { server, .. } => (server.clone(), 0),
        ProxyProtocol::Shadowsocks { server, .. } => (server.clone(), 0),
        ProxyProtocol::Hysteria2 { server, .. } => (server.clone(), 0),
        ProxyProtocol::Tuic { server, .. } => (server.clone(), 0),
        ProxyProtocol::Wireguard { server, .. } => (server.clone(), 0),
    };
    
    let mut node = node;
    
    if let Ok((country, country_code)) = get_country_by_ip(&server).await {
        node.country = Some(country);
        node.country_code = Some(country_code);
    }
    
    // Save node
    {
        let mut nodes = state.nodes.write();
        nodes.push(node.clone());
    }
    
    state.add_log(format!("Manual node added: {}", node.name));
    
    Ok(node)
}

#[tauri::command]
pub fn remove_node(state: State<'_, AppState>, node_id: String) -> Result<(), String> {
    let mut nodes = state.nodes.write();
    nodes.retain(|n| n.id != node_id);
    
    state.add_log(format!("Node removed: {}", node_id));
    
    Ok(())
}
