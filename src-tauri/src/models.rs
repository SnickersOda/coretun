use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub update_interval: u64, // hours
    pub last_updated: Option<DateTime<Utc>>,
    pub enabled: bool,
    pub node_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ProxyProtocol {
    #[serde(rename = "vless")]
    Vless {
        server: String,
        port: u16,
        uuid: String,
        flow: Option<String>,
        encryption: String,
        network: String,
        transport: TransportConfig,
        tls: Option<TlsConfig>,
    },
    #[serde(rename = "vmess")]
    Vmess {
        server: String,
        port: u16,
        uuid: String,
        alter_id: u16,
        cipher: String,
        network: String,
        transport: TransportConfig,
        tls: Option<TlsConfig>,
    },
    #[serde(rename = "trojan")]
    Trojan {
        server: String,
        port: u16,
        password: String,
        network: String,
        transport: TransportConfig,
        tls: Option<TlsConfig>,
    },
    #[serde(rename = "shadowsocks")]
    Shadowsocks {
        server: String,
        port: u16,
        method: String,
        password: String,
        plugin: Option<String>,
        plugin_opts: Option<String>,
    },
    #[serde(rename = "hysteria2")]
    Hysteria2 {
        server: String,
        port: u16,
        password: String,
        obfs: Option<String>,
        obfs_password: Option<String>,
        sni: Option<String>,
        skip_cert_verify: bool,
    },
    #[serde(rename = "tuic")]
    Tuic {
        server: String,
        port: u16,
        uuid: String,
        password: String,
        congestion_control: String,
        udp_relay_mode: String,
        sni: Option<String>,
        skip_cert_verify: bool,
    },
    #[serde(rename = "wireguard")]
    Wireguard {
        server: String,
        port: u16,
        private_key: String,
        public_key: String,
        preshared_key: Option<String>,
        addresses: Vec<String>,
        mtu: Option<u16>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ws: Option<WsConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grpc: Option<GrpcConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2: Option<H2Config>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsConfig {
    pub path: String,
    pub headers: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrpcConfig {
    pub service_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H2Config {
    pub path: String,
    pub host: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub enabled: bool,
    pub server_name: Option<String>,
    pub skip_cert_verify: bool,
    pub alpn: Option<Vec<String>>,
    pub fingerprint: Option<String>,
    pub reality: Option<RealityConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealityConfig {
    pub public_key: String,
    pub short_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyNode {
    pub id: String,
    pub name: String,
    pub subscription_id: Option<String>,
    pub protocol: ProxyProtocol,
    pub latency: Option<u32>, // ms
    pub country: Option<String>,
    pub country_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub node_id: Option<String>,
    pub node_name: Option<String>,
    pub mode: ProxyMode,
    pub uptime: u64, // seconds
    pub connected_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProxyMode {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "tun")]
    Tun,
    #[serde(rename = "manual")]
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficStats {
    pub upload: u64,   // bytes
    pub download: u64, // bytes
    pub upload_speed: u64,   // bytes/s
    pub download_speed: u64, // bytes/s
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub rule_type: RuleType,
    pub action: RuleAction,
    pub priority: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RuleType {
    #[serde(rename = "domain")]
    Domain { patterns: Vec<String> },
    #[serde(rename = "ip")]
    Ip { cidrs: Vec<String> },
    #[serde(rename = "geosite")]
    GeoSite { codes: Vec<String> },
    #[serde(rename = "geoip")]
    GeoIp { codes: Vec<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleAction {
    #[serde(rename = "proxy")]
    Proxy,
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "block")]
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub general: GeneralSettings,
    pub proxy: ProxySettings,
    pub connection: ConnectionSettings,
    pub subscription: SubscriptionSettings,
    pub appearance: AppearanceSettings,
    pub advanced: AdvancedSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub launch_at_startup: bool,
    pub minimize_to_tray: bool,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySettings {
    pub socks5_port: u16,
    pub http_port: u16,
    pub allow_lan: bool,
    pub use_system_proxy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSettings {
    pub auto_connect: bool,
    pub reconnect_on_network_change: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionSettings {
    pub update_interval: u64, // hours
    pub use_proxy_for_update: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceSettings {
    pub theme: String, // "dark", "light", "system"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedSettings {
    pub log_level: String,
    pub custom_core_path: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            general: GeneralSettings {
                launch_at_startup: false,
                minimize_to_tray: true,
                language: "en".to_string(),
            },
            proxy: ProxySettings {
                socks5_port: 10808,
                http_port: 10809,
                allow_lan: false,
                use_system_proxy: true,
            },
            connection: ConnectionSettings {
                auto_connect: false,
                reconnect_on_network_change: true,
            },
            subscription: SubscriptionSettings {
                update_interval: 24,
                use_proxy_for_update: false,
            },
            appearance: AppearanceSettings {
                theme: "dark".to_string(),
            },
            advanced: AdvancedSettings {
                log_level: "info".to_string(),
                custom_core_path: None,
            },
        }
    }
}
