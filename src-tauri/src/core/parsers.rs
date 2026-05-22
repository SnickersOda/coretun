use crate::models::*;
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use serde_json::Value;
use std::collections::HashMap;
use url::Url;
use yaml_rust::YamlLoader;
use regex::Regex;

// Extract country code from server name
fn extract_country_code(name: &str) -> Option<String> {
    let upper_name = name.to_uppercase();
    
    // First try: Look for 2-letter country codes
    let valid_codes = vec![
        "US", "RU", "DE", "FR", "NL", "ES", "CA", "JP", "KR", "CN", "SG", "TR", "PL", "UA", 
        "GB", "UK", "IT", "BR", "AU", "IN", "HK", "TW", "SE", "NO", "FI", "DK", "CH", "AT", 
        "BE", "CZ", "IE", "PT", "GR", "RO", "HU", "BG", "HR", "SK", "SI", "LT", "LV", "EE", 
        "IS", "LU", "MT", "CY"
    ];
    
    // Try to find country code pattern
    if let Ok(re) = Regex::new(r"\b([A-Z]{2})\b") {
        if let Some(caps) = re.captures(&upper_name) {
            if let Some(code) = caps.get(1) {
                let code_str = code.as_str();
                if valid_codes.contains(&code_str) {
                    return Some(if code_str == "UK" { "GB".to_string() } else { code_str.to_string() });
                }
            }
        }
    }
    
    // Second try: Country name matching
    let country_map: HashMap<&str, &str> = [
        ("РОССИЯ", "RU"), ("RUSSIA", "RU"),
        ("ГЕРМАНИЯ", "DE"), ("GERMANY", "DE"),
        ("ФРАНЦИЯ", "FR"), ("FRANCE", "FR"),
        ("НИДЕРЛАНДЫ", "NL"), ("NETHERLANDS", "NL"), ("HOLLAND", "NL"),
        ("ИСПАНИЯ", "ES"), ("SPAIN", "ES"),
        ("США", "US"), ("USA", "US"), ("UNITED STATES", "US"), ("AMERICA", "US"),
        ("КАНАДА", "CA"), ("CANADA", "CA"),
        ("ЯПОНИЯ", "JP"), ("JAPAN", "JP"),
        ("КОРЕЯ", "KR"), ("KOREA", "KR"), ("SOUTH KOREA", "KR"),
        ("КИТАЙ", "CN"), ("CHINA", "CN"),
        ("СИНГАПУР", "SG"), ("SINGAPORE", "SG"),
        ("ТУРЦИЯ", "TR"), ("TURKEY", "TR"), ("TÜRKIYE", "TR"),
        ("ПОЛЬША", "PL"), ("POLAND", "PL"),
        ("УКРАИНА", "UA"), ("UKRAINE", "UA"),
        ("ВЕЛИКОБРИТАНИЯ", "GB"), ("UNITED KINGDOM", "GB"), ("BRITAIN", "GB"), ("ENGLAND", "GB"),
        ("ИТАЛИЯ", "IT"), ("ITALY", "IT"),
        ("БРАЗИЛИЯ", "BR"), ("BRAZIL", "BR"),
        ("АВСТРАЛИЯ", "AU"), ("AUSTRALIA", "AU"),
        ("ИНДИЯ", "IN"), ("INDIA", "IN"),
        ("ГОНКОНГ", "HK"), ("HONG KONG", "HK"), ("HONGKONG", "HK"),
        ("ТАЙВАНЬ", "TW"), ("TAIWAN", "TW"),
    ].iter().cloned().collect();
    
    for (country, code) in country_map.iter() {
        if upper_name.contains(country) {
            return Some(code.to_string());
        }
    }
    
    None
}

pub async fn parse_subscription(_url: &str, content: &str) -> Result<Vec<ProxyNode>> {
    // Log first 500 chars of content for debugging
    let preview = if content.len() > 500 {
        &content[..500]
    } else {
        content
    };
    eprintln!("Subscription content preview: {}", preview);
    eprintln!("Content length: {}", content.len());
    
    // Try different formats - only accept if we get nodes
    if let Ok(nodes) = parse_clash_yaml(content) {
        if !nodes.is_empty() {
            eprintln!("Parsed as Clash YAML: {} nodes", nodes.len());
            return Ok(nodes);
        }
    }
    
    if let Ok(nodes) = parse_singbox_json(content) {
        if !nodes.is_empty() {
            eprintln!("Parsed as Sing-Box JSON: {} nodes", nodes.len());
            return Ok(nodes);
        }
    }
    
    if let Ok(nodes) = parse_v2ray_json(content) {
        if !nodes.is_empty() {
            eprintln!("Parsed as V2Ray JSON: {} nodes", nodes.len());
            return Ok(nodes);
        }
    }
    
    if let Ok(nodes) = parse_base64_nodes(content) {
        if !nodes.is_empty() {
            eprintln!("Parsed as Base64: {} nodes", nodes.len());
            return Ok(nodes);
        }
    }
    
    if let Ok(nodes) = parse_plain_uris(content) {
        if !nodes.is_empty() {
            eprintln!("Parsed as plain URIs: {} nodes", nodes.len());
            return Ok(nodes);
        }
    }
    
    eprintln!("Failed to parse subscription in any known format");
    Err(anyhow!("Unknown subscription format or no valid nodes found"))
}

fn parse_clash_yaml(content: &str) -> Result<Vec<ProxyNode>> {
    let docs = YamlLoader::load_from_str(content)?;
    let doc = &docs[0];
    
    let mut nodes = Vec::new();
    
    if let Some(proxies) = doc["proxies"].as_vec() {
        for proxy in proxies {
            if let Some(node) = parse_clash_proxy(proxy) {
                nodes.push(node);
            }
        }
    }
    
    if let Some(proxy_providers) = doc["proxy-providers"].as_hash() {
        for (_, provider) in proxy_providers {
            if let Some(proxies) = provider["proxies"].as_vec() {
                for proxy in proxies {
                    if let Some(node) = parse_clash_proxy(proxy) {
                        nodes.push(node);
                    }
                }
            }
        }
    }
    
    Ok(nodes)
}

fn parse_clash_proxy(proxy: &yaml_rust::Yaml) -> Option<ProxyNode> {
    let proxy_type = proxy["type"].as_str()?;
    let name = proxy["name"].as_str()?.to_string();
    let server = proxy["server"].as_str()?.to_string();
    let port = proxy["port"].as_i64()? as u16;
    
    let protocol = match proxy_type {
        "vless" => {
            let uuid = proxy["uuid"].as_str()?.to_string();
            let network = proxy["network"].as_str().unwrap_or("tcp").to_string();
            
            let transport = parse_clash_transport(proxy, &network);
            let tls = parse_clash_tls(proxy);
            
            ProxyProtocol::Vless {
                server: server.clone(),
                port,
                uuid,
                flow: proxy["flow"].as_str().map(|s| s.to_string()),
                encryption: proxy["encryption"].as_str().unwrap_or("none").to_string(),
                network,
                transport,
                tls,
            }
        }
        "vmess" => {
            let uuid = proxy["uuid"].as_str()?.to_string();
            let network = proxy["network"].as_str().unwrap_or("tcp").to_string();
            
            let transport = parse_clash_transport(proxy, &network);
            let tls = parse_clash_tls(proxy);
            
            ProxyProtocol::Vmess {
                server: server.clone(),
                port,
                uuid,
                alter_id: proxy["alterId"].as_i64().unwrap_or(0) as u16,
                cipher: proxy["cipher"].as_str().unwrap_or("auto").to_string(),
                network,
                transport,
                tls,
            }
        }
        "trojan" => {
            let password = proxy["password"].as_str()?.to_string();
            let network = proxy["network"].as_str().unwrap_or("tcp").to_string();
            
            let transport = parse_clash_transport(proxy, &network);
            let tls = parse_clash_tls(proxy);
            
            ProxyProtocol::Trojan {
                server: server.clone(),
                port,
                password,
                network,
                transport,
                tls,
            }
        }
        "ss" => {
            let cipher = proxy["cipher"].as_str()?.to_string();
            let password = proxy["password"].as_str()?.to_string();
            
            ProxyProtocol::Shadowsocks {
                server: server.clone(),
                port,
                method: cipher,
                password,
                plugin: proxy["plugin"].as_str().map(|s| s.to_string()),
                plugin_opts: proxy["plugin-opts"].as_str().map(|s| s.to_string()),
            }
        }
        "hysteria2" => {
            let password = proxy["password"].as_str()?.to_string();
            
            ProxyProtocol::Hysteria2 {
                server: server.clone(),
                port,
                password,
                obfs: proxy["obfs"].as_str().map(|s| s.to_string()),
                obfs_password: proxy["obfs-password"].as_str().map(|s| s.to_string()),
                sni: proxy["sni"].as_str().map(|s| s.to_string()),
                skip_cert_verify: proxy["skip-cert-verify"].as_bool().unwrap_or(false),
            }
        }
        _ => return None,
    };
    
    let country_code = extract_country_code(&name);
    eprintln!("Node '{}' -> country_code: {:?}", name, country_code);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol,
        latency: None,
        country: None,
        country_code,
    })
}

fn parse_clash_transport(proxy: &yaml_rust::Yaml, network: &str) -> TransportConfig {
    let mut config = TransportConfig {
        ws: None,
        grpc: None,
        h2: None,
    };
    
    match network {
        "ws" => {
            if let Some(ws_opts) = proxy["ws-opts"].as_hash() {
                let path = ws_opts.get(&yaml_rust::Yaml::String("path".to_string()))
                    .and_then(|v| v.as_str())
                    .unwrap_or("/")
                    .to_string();
                
                config.ws = Some(WsConfig {
                    path,
                    headers: None,
                });
            }
        }
        "grpc" => {
            if let Some(grpc_opts) = proxy["grpc-opts"].as_hash() {
                let service_name = grpc_opts.get(&yaml_rust::Yaml::String("grpc-service-name".to_string()))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                
                config.grpc = Some(GrpcConfig { service_name });
            }
        }
        "h2" => {
            if let Some(h2_opts) = proxy["h2-opts"].as_hash() {
                let path = h2_opts.get(&yaml_rust::Yaml::String("path".to_string()))
                    .and_then(|v| v.as_str())
                    .unwrap_or("/")
                    .to_string();
                
                config.h2 = Some(H2Config {
                    path,
                    host: vec![],
                });
            }
        }
        _ => {}
    }
    
    config
}

fn parse_clash_tls(proxy: &yaml_rust::Yaml) -> Option<TlsConfig> {
    let tls_enabled = proxy["tls"].as_bool().unwrap_or(false);
    
    if !tls_enabled {
        return None;
    }
    
    Some(TlsConfig {
        enabled: true,
        server_name: proxy["sni"].as_str().map(|s| s.to_string()),
        skip_cert_verify: proxy["skip-cert-verify"].as_bool().unwrap_or(false),
        alpn: None,
        fingerprint: proxy["fingerprint"].as_str().map(|s| s.to_string()),
        reality: None,
    })
}

fn parse_singbox_json(content: &str) -> Result<Vec<ProxyNode>> {
    let json: Value = serde_json::from_str(content)?;
    let mut nodes = Vec::new();
    
    if let Some(outbounds) = json["outbounds"].as_array() {
        for outbound in outbounds {
            if let Some(node) = parse_singbox_outbound(outbound) {
                nodes.push(node);
            }
        }
    }
    
    Ok(nodes)
}

fn parse_singbox_outbound(_outbound: &Value) -> Option<ProxyNode> {
    let _outbound_type = _outbound["type"].as_str()?;
    
    if _outbound_type == "direct" || _outbound_type == "block" {
        return None;
    }
    
    let _tag = _outbound["tag"].as_str()?.to_string();
    let _server = _outbound["server"].as_str()?.to_string();
    let _port = _outbound["server_port"].as_u64()? as u16;
    
    // Simplified parsing - full implementation would handle all sing-box formats
    None
}

fn parse_v2ray_json(content: &str) -> Result<Vec<ProxyNode>> {
    let json: Value = serde_json::from_str(content)?;
    let mut nodes = Vec::new();
    
    if let Some(outbounds) = json["outbounds"].as_array() {
        for outbound in outbounds {
            if let Some(node) = parse_v2ray_outbound(outbound) {
                nodes.push(node);
            }
        }
    }
    
    Ok(nodes)
}

fn parse_v2ray_outbound(outbound: &Value) -> Option<ProxyNode> {
    let protocol = outbound["protocol"].as_str()?;
    
    if protocol == "freedom" || protocol == "blackhole" {
        return None;
    }
    
    // Simplified parsing
    None
}

fn parse_base64_nodes(content: &str) -> Result<Vec<ProxyNode>> {
    let decoded = general_purpose::STANDARD.decode(content.trim())?;
    let text = String::from_utf8(decoded)?;
    parse_plain_uris(&text)
}

fn parse_plain_uris(content: &str) -> Result<Vec<ProxyNode>> {
    let mut nodes = Vec::new();
    
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        
        if let Some(node) = parse_uri(line) {
            nodes.push(node);
        }
    }
    
    if nodes.is_empty() {
        return Err(anyhow!("No valid nodes found"));
    }
    
    Ok(nodes)
}

pub fn parse_uri(uri: &str) -> Option<ProxyNode> {
    if uri.starts_with("vless://") {
        parse_vless_uri(uri)
    } else if uri.starts_with("vmess://") {
        parse_vmess_uri(uri)
    } else if uri.starts_with("trojan://") {
        parse_trojan_uri(uri)
    } else if uri.starts_with("ss://") {
        parse_ss_uri(uri)
    } else if uri.starts_with("hysteria2://") || uri.starts_with("hy2://") {
        parse_hysteria2_uri(uri)
    } else {
        None
    }
}

fn parse_vless_uri(uri: &str) -> Option<ProxyNode> {
    let url = Url::parse(uri).ok()?;
    let uuid = url.username().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    
    let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
    
    let network = params.get("type").map(|s| s.as_str()).unwrap_or("tcp").to_string();
    let security = params.get("security").map(|s| s.as_str()).unwrap_or("none");
    
    let mut transport = TransportConfig {
        ws: None,
        grpc: None,
        h2: None,
    };
    
    match network.as_str() {
        "ws" => {
            transport.ws = Some(WsConfig {
                path: params.get("path").cloned().unwrap_or_else(|| "/".to_string()),
                headers: None,
            });
        }
        "grpc" => {
            transport.grpc = Some(GrpcConfig {
                service_name: params.get("serviceName").cloned().unwrap_or_default(),
            });
        }
        "h2" => {
            transport.h2 = Some(H2Config {
                path: params.get("path").cloned().unwrap_or_else(|| "/".to_string()),
                host: params.get("host").map(|h| vec![h.clone()]).unwrap_or_default(),
            });
        }
        _ => {}
    }
    
    let tls = if security != "none" {
        Some(TlsConfig {
            enabled: true,
            server_name: params.get("sni").cloned(),
            skip_cert_verify: params.get("allowInsecure").map(|v| v == "1").unwrap_or(false),
            alpn: params.get("alpn").map(|s| s.split(',').map(|s| s.to_string()).collect()),
            fingerprint: params.get("fp").cloned(),
            reality: if security == "reality" {
                Some(RealityConfig {
                    public_key: params.get("pbk").cloned().unwrap_or_default(),
                    short_id: params.get("sid").cloned().unwrap_or_default(),
                })
            } else {
                None
            },
        })
    } else {
        None
    };
    
    let name = url.fragment().unwrap_or("VLESS Node").to_string();
    let country_code = extract_country_code(&name);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol: ProxyProtocol::Vless {
            server,
            port,
            uuid,
            flow: params.get("flow").cloned(),
            encryption: params.get("encryption").cloned().unwrap_or_else(|| "none".to_string()),
            network,
            transport,
            tls,
        },
        latency: None,
        country: None,
        country_code,
    })
}

fn parse_vmess_uri(uri: &str) -> Option<ProxyNode> {
    let encoded = uri.strip_prefix("vmess://")?;
    let decoded = general_purpose::STANDARD.decode(encoded).ok()?;
    let json_str = String::from_utf8(decoded).ok()?;
    let json: Value = serde_json::from_str(&json_str).ok()?;
    
    let server = json["add"].as_str()?.to_string();
    let port = json["port"].as_str()?.parse().ok()?;
    let uuid = json["id"].as_str()?.to_string();
    let name = json["ps"].as_str().unwrap_or("VMess Node").to_string();
    
    let network = json["net"].as_str().unwrap_or("tcp").to_string();
    let tls_str = json["tls"].as_str().unwrap_or("none");
    
    let mut transport = TransportConfig {
        ws: None,
        grpc: None,
        h2: None,
    };
    
    match network.as_str() {
        "ws" => {
            transport.ws = Some(WsConfig {
                path: json["path"].as_str().unwrap_or("/").to_string(),
                headers: json["host"].as_str().map(|h| {
                    let mut map = HashMap::new();
                    map.insert("Host".to_string(), h.to_string());
                    map
                }),
            });
        }
        "grpc" => {
            transport.grpc = Some(GrpcConfig {
                service_name: json["path"].as_str().unwrap_or("").to_string(),
            });
        }
        _ => {}
    }
    
    let tls = if tls_str == "tls" {
        Some(TlsConfig {
            enabled: true,
            server_name: json["sni"].as_str().map(|s| s.to_string()),
            skip_cert_verify: false,
            alpn: None,
            fingerprint: None,
            reality: None,
        })
    } else {
        None
    };
    
    let country_code = extract_country_code(&name);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol: ProxyProtocol::Vmess {
            server,
            port,
            uuid,
            alter_id: json["aid"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0),
            cipher: json["scy"].as_str().unwrap_or("auto").to_string(),
            network,
            transport,
            tls,
        },
        latency: None,
        country: None,
        country_code,
    })
}

fn parse_trojan_uri(uri: &str) -> Option<ProxyNode> {
    let url = Url::parse(uri).ok()?;
    let password = url.username().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    
    let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let network = params.get("type").map(|s| s.as_str()).unwrap_or("tcp").to_string();
    
    let mut transport = TransportConfig {
        ws: None,
        grpc: None,
        h2: None,
    };
    
    if network == "ws" {
        transport.ws = Some(WsConfig {
            path: params.get("path").cloned().unwrap_or_else(|| "/".to_string()),
            headers: None,
        });
    }
    
    let tls = Some(TlsConfig {
        enabled: true,
        server_name: params.get("sni").cloned(),
        skip_cert_verify: params.get("allowInsecure").map(|v| v == "1").unwrap_or(false),
        alpn: None,
        fingerprint: None,
        reality: None,
    });
    
    let name = url.fragment().unwrap_or("Trojan Node").to_string();
    let country_code = extract_country_code(&name);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol: ProxyProtocol::Trojan {
            server,
            port,
            password,
            network,
            transport,
            tls,
        },
        latency: None,
        country: None,
        country_code,
    })
}

fn parse_ss_uri(uri: &str) -> Option<ProxyNode> {
    let url = Url::parse(uri).ok()?;
    let server = url.host_str()?.to_string();
    let port = url.port()?;
    
    let userinfo = url.username();
    let decoded = general_purpose::STANDARD.decode(userinfo).ok()?;
    let decoded_str = String::from_utf8(decoded).ok()?;
    
    let parts: Vec<&str> = decoded_str.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    
    let method = parts[0].to_string();
    let password = parts[1].to_string();
    let name = url.fragment().unwrap_or("SS Node").to_string();
    let country_code = extract_country_code(&name);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol: ProxyProtocol::Shadowsocks {
            server,
            port,
            method,
            password,
            plugin: None,
            plugin_opts: None,
        },
        latency: None,
        country: None,
        country_code,
    })
}

fn parse_hysteria2_uri(uri: &str) -> Option<ProxyNode> {
    let uri = uri.replace("hy2://", "hysteria2://");
    let url = Url::parse(&uri).ok()?;
    let password = url.username().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    
    let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let name = url.fragment().unwrap_or("Hysteria2 Node").to_string();
    let country_code = extract_country_code(&name);
    
    Some(ProxyNode {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        subscription_id: None,
        protocol: ProxyProtocol::Hysteria2 {
            server,
            port,
            password,
            obfs: params.get("obfs").cloned(),
            obfs_password: params.get("obfs-password").cloned(),
            sni: params.get("sni").cloned(),
            skip_cert_verify: params.get("insecure").map(|v| v == "1").unwrap_or(false),
        },
        latency: None,
        country: None,
        country_code,
    })
}
