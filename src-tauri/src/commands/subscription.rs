use crate::core::parsers::parse_subscription;
use crate::models::*;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn add_subscription(
    state: State<'_, AppState>,
    name: String,
    url: String,
    update_interval: u64,
) -> Result<Subscription, String> {
    state.add_log(format!("Adding subscription: {}", name));
    
    // Fetch subscription content
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch subscription: {}", e))?;
    
    let content = response
        .text()
        .await
        .map_err(|e| format!("Failed to read subscription: {}", e))?;
    
    // Parse nodes
    let mut nodes = parse_subscription(&url, &content)
        .await
        .map_err(|e| format!("Failed to parse subscription: {}", e))?;
    
    let subscription = Subscription {
        id: uuid::Uuid::new_v4().to_string(),
        name: name.clone(),
        url,
        update_interval,
        last_updated: Some(chrono::Utc::now()),
        enabled: true,
        node_count: nodes.len(),
    };
    
    // Set subscription ID for all nodes
    for node in &mut nodes {
        node.subscription_id = Some(subscription.id.clone());
    }
    
    // Save subscription
    {
        let mut subs = state.subscriptions.write();
        subs.push(subscription.clone());
    }
    
    // Save nodes
    {
        let mut all_nodes = state.nodes.write();
        all_nodes.extend(nodes);
    }
    
    // Persist to disk
    state.save_subscriptions().ok();
    state.save_nodes().ok();
    
    state.add_log(format!("Subscription added: {} ({} nodes)", name, subscription.node_count));
    
    Ok(subscription)
}

#[tauri::command]
pub async fn remove_subscription(
    state: State<'_, AppState>,
    subscription_id: String,
) -> Result<(), String> {
    state.add_log(format!("Removing subscription: {}", subscription_id));
    
    // Remove subscription
    {
        let mut subs = state.subscriptions.write();
        subs.retain(|s| s.id != subscription_id);
    }
    
    // Remove associated nodes
    {
        let mut nodes = state.nodes.write();
        nodes.retain(|n| n.subscription_id.as_ref() != Some(&subscription_id));
    }
    
    // Persist to disk
    state.save_subscriptions().ok();
    state.save_nodes().ok();
    
    state.add_log("Subscription removed".to_string());
    
    Ok(())
}

#[tauri::command]
pub async fn update_subscription(
    state: State<'_, AppState>,
    subscription_id: String,
) -> Result<usize, String> {
    state.add_log(format!("Updating subscription: {}", subscription_id));
    
    let (url, name) = {
        let subs = state.subscriptions.read();
        let sub = subs
            .iter()
            .find(|s| s.id == subscription_id)
            .ok_or_else(|| "Subscription not found".to_string())?;
        (sub.url.clone(), sub.name.clone())
    };
    
    // Fetch subscription content
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch subscription: {}", e))?;
    
    let content = response
        .text()
        .await
        .map_err(|e| format!("Failed to read subscription: {}", e))?;
    
    // Parse nodes
    let mut nodes = parse_subscription(&url, &content)
        .await
        .map_err(|e| format!("Failed to parse subscription: {}", e))?;
    
    // Set subscription ID for all nodes
    for node in &mut nodes {
        node.subscription_id = Some(subscription_id.clone());
    }
    
    let node_count = nodes.len();
    
    // Remove old nodes
    {
        let mut all_nodes = state.nodes.write();
        all_nodes.retain(|n| n.subscription_id.as_ref() != Some(&subscription_id));
        all_nodes.extend(nodes);
    }
    
    // Update subscription
    {
        let mut subs = state.subscriptions.write();
        if let Some(sub) = subs.iter_mut().find(|s| s.id == subscription_id) {
            sub.last_updated = Some(chrono::Utc::now());
            sub.node_count = node_count;
        }
    }
    
    // Persist to disk
    state.save_subscriptions().ok();
    state.save_nodes().ok();
    
    state.add_log(format!("Subscription updated: {} ({} nodes)", name, node_count));
    
    Ok(node_count)
}

#[tauri::command]
pub fn get_subscriptions(state: State<'_, AppState>) -> Result<Vec<Subscription>, String> {
    let subs = state.subscriptions.read();
    Ok(subs.clone())
}
