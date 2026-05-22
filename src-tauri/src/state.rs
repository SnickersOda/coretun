use crate::models::*;
use parking_lot::RwLock;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use std::path::PathBuf;

pub struct AppState {
    pub app_handle: AppHandle,
    pub subscriptions: Arc<RwLock<Vec<Subscription>>>,
    pub nodes: Arc<RwLock<Vec<ProxyNode>>>,
    pub connection_status: Arc<RwLock<ConnectionStatus>>,
    pub traffic_stats: Arc<RwLock<TrafficStats>>,
    pub routing_rules: Arc<RwLock<Vec<RoutingRule>>>,
    pub settings: Arc<RwLock<Settings>>,
    pub xray_process: Arc<RwLock<Option<std::process::Child>>>,
    pub logs: Arc<RwLock<Vec<String>>>,
}

impl AppState {
    pub fn new(app_handle: AppHandle) -> Self {
        let state = Self {
            app_handle: app_handle.clone(),
            subscriptions: Arc::new(RwLock::new(Vec::new())),
            nodes: Arc::new(RwLock::new(Vec::new())),
            connection_status: Arc::new(RwLock::new(ConnectionStatus {
                connected: false,
                node_id: None,
                node_name: None,
                mode: ProxyMode::System,
                uptime: 0,
                connected_at: None,
            })),
            traffic_stats: Arc::new(RwLock::new(TrafficStats {
                upload: 0,
                download: 0,
                upload_speed: 0,
                download_speed: 0,
            })),
            routing_rules: Arc::new(RwLock::new(Vec::new())),
            settings: Arc::new(RwLock::new(Settings::default())),
            xray_process: Arc::new(RwLock::new(None)),
            logs: Arc::new(RwLock::new(Vec::new())),
        };
        
        // Load persisted data
        if let Err(e) = state.load_data() {
            eprintln!("Failed to load persisted data: {}", e);
        }
        
        state
    }

    pub fn add_log(&self, message: String) {
        let mut logs = self.logs.write();
        logs.push(format!("[{}] {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"), message));
        if logs.len() > 1000 {
            logs.drain(0..100);
        }
    }
    
    fn get_data_dir(&self) -> Result<PathBuf, String> {
        self.app_handle
            .path()
            .app_data_dir()
            .map_err(|e| format!("Failed to get app data dir: {}", e))
    }
    
    pub fn load_data(&self) -> Result<(), String> {
        let data_dir = self.get_data_dir()?;
        
        // Load subscriptions
        let subs_path = data_dir.join("subscriptions.json");
        if subs_path.exists() {
            let content = std::fs::read_to_string(&subs_path)
                .map_err(|e| format!("Failed to read subscriptions: {}", e))?;
            let subs: Vec<Subscription> = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse subscriptions: {}", e))?;
            *self.subscriptions.write() = subs;
        }
        
        // Load nodes
        let nodes_path = data_dir.join("nodes.json");
        if nodes_path.exists() {
            let content = std::fs::read_to_string(&nodes_path)
                .map_err(|e| format!("Failed to read nodes: {}", e))?;
            let nodes: Vec<ProxyNode> = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse nodes: {}", e))?;
            *self.nodes.write() = nodes;
        }
        
        Ok(())
    }
    
    pub fn save_subscriptions(&self) -> Result<(), String> {
        let data_dir = self.get_data_dir()?;
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| format!("Failed to create data dir: {}", e))?;
        
        let subs_path = data_dir.join("subscriptions.json");
        let subs = self.subscriptions.read();
        let content = serde_json::to_string_pretty(&*subs)
            .map_err(|e| format!("Failed to serialize subscriptions: {}", e))?;
        std::fs::write(&subs_path, content)
            .map_err(|e| format!("Failed to write subscriptions: {}", e))?;
        
        Ok(())
    }
    
    pub fn save_nodes(&self) -> Result<(), String> {
        let data_dir = self.get_data_dir()?;
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| format!("Failed to create data dir: {}", e))?;
        
        let nodes_path = data_dir.join("nodes.json");
        let nodes = self.nodes.read();
        let content = serde_json::to_string_pretty(&*nodes)
            .map_err(|e| format!("Failed to serialize nodes: {}", e))?;
        std::fs::write(&nodes_path, content)
            .map_err(|e| format!("Failed to write nodes: {}", e))?;
        
        Ok(())
    }
}
