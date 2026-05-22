use crate::models::*;
use anyhow::Result;
use serde_json::{json, Value};

pub fn build_xray_config(
    node: &ProxyNode,
    settings: &Settings,
    routing_rules: &[RoutingRule],
    mode: &ProxyMode,
) -> Result<Value> {
    let outbound = build_outbound(&node.protocol)?;
    
    let inbounds = match mode {
        ProxyMode::System | ProxyMode::Manual => {
            vec![
                json!({
                    "tag": "socks-in",
                    "protocol": "socks",
                    "listen": if settings.proxy.allow_lan { "0.0.0.0" } else { "127.0.0.1" },
                    "port": settings.proxy.socks5_port,
                    "settings": {
                        "auth": "noauth",
                        "udp": true
                    }
                }),
                json!({
                    "tag": "http-in",
                    "protocol": "http",
                    "listen": if settings.proxy.allow_lan { "0.0.0.0" } else { "127.0.0.1" },
                    "port": settings.proxy.http_port
                })
            ]
        }
        ProxyMode::Tun => {
            vec![json!({
                "tag": "tun-in",
                "protocol": "tun",
                "settings": {
                    "mtu": 9000,
                    "address": ["10.0.85.1/24"],
                    "gateway": "10.0.85.1",
                    "stack": "system"
                }
            })]
        }
    };
    
    let routing = build_routing(routing_rules);
    
    let config = json!({
        "log": {
            "loglevel": settings.advanced.log_level
        },
        "inbounds": inbounds,
        "outbounds": [
            outbound,
            json!({
                "tag": "direct",
                "protocol": "freedom"
            }),
            json!({
                "tag": "block",
                "protocol": "blackhole"
            })
        ],
        "routing": routing,
        "dns": {
            "servers": [
                {
                    "address": "8.8.8.8",
                    "domains": ["geosite:geolocation-!cn"]
                },
                {
                    "address": "223.5.5.5",
                    "domains": ["geosite:cn"]
                },
                "localhost"
            ]
        }
    });
    
    Ok(config)
}

fn build_outbound(protocol: &ProxyProtocol) -> Result<Value> {
    match protocol {
        ProxyProtocol::Vless {
            server,
            port,
            uuid,
            flow,
            encryption,
            network,
            transport,
            tls,
        } => {
            let outbound = json!({
                "tag": "proxy",
                "protocol": "vless",
                "settings": {
                    "vnext": [{
                        "address": server,
                        "port": port,
                        "users": [{
                            "id": uuid,
                            "encryption": encryption,
                            "flow": flow
                        }]
                    }]
                },
                "streamSettings": build_stream_settings(network, transport, tls)
            });
            
            Ok(outbound)
        }
        ProxyProtocol::Vmess {
            server,
            port,
            uuid,
            alter_id,
            cipher,
            network,
            transport,
            tls,
        } => {
            Ok(json!({
                "tag": "proxy",
                "protocol": "vmess",
                "settings": {
                    "vnext": [{
                        "address": server,
                        "port": port,
                        "users": [{
                            "id": uuid,
                            "alterId": alter_id,
                            "security": cipher
                        }]
                    }]
                },
                "streamSettings": build_stream_settings(network, transport, tls)
            }))
        }
        ProxyProtocol::Trojan {
            server,
            port,
            password,
            network,
            transport,
            tls,
        } => {
            Ok(json!({
                "tag": "proxy",
                "protocol": "trojan",
                "settings": {
                    "servers": [{
                        "address": server,
                        "port": port,
                        "password": password
                    }]
                },
                "streamSettings": build_stream_settings(network, transport, tls)
            }))
        }
        ProxyProtocol::Shadowsocks {
            server,
            port,
            method,
            password,
            plugin: _,
            plugin_opts: _,
        } => {
            Ok(json!({
                "tag": "proxy",
                "protocol": "shadowsocks",
                "settings": {
                    "servers": [{
                        "address": server,
                        "port": port,
                        "method": method,
                        "password": password
                    }]
                }
            }))
        }
        _ => {
            // For protocols not directly supported by xray-core, return a basic config
            Ok(json!({
                "tag": "proxy",
                "protocol": "freedom"
            }))
        }
    }
}

fn build_stream_settings(
    network: &str,
    transport: &TransportConfig,
    tls: &Option<TlsConfig>,
) -> Value {
    let mut settings = json!({
        "network": network
    });
    
    match network {
        "ws" => {
            if let Some(ws) = &transport.ws {
                settings["wsSettings"] = json!({
                    "path": ws.path,
                    "headers": ws.headers
                });
            }
        }
        "grpc" => {
            if let Some(grpc) = &transport.grpc {
                settings["grpcSettings"] = json!({
                    "serviceName": grpc.service_name
                });
            }
        }
        "h2" => {
            if let Some(h2) = &transport.h2 {
                settings["httpSettings"] = json!({
                    "path": h2.path,
                    "host": h2.host
                });
            }
        }
        _ => {}
    }
    
    if let Some(tls_config) = tls {
        if tls_config.enabled {
            let security = if tls_config.reality.is_some() {
                "reality"
            } else {
                "tls"
            };
            
            settings["security"] = json!(security);
            
            let mut tls_settings = json!({
                "serverName": tls_config.server_name,
                "allowInsecure": tls_config.skip_cert_verify
            });
            
            if let Some(alpn) = &tls_config.alpn {
                tls_settings["alpn"] = json!(alpn);
            }
            
            if let Some(fp) = &tls_config.fingerprint {
                tls_settings["fingerprint"] = json!(fp);
            }
            
            if let Some(reality) = &tls_config.reality {
                settings["realitySettings"] = json!({
                    "serverName": tls_config.server_name,
                    "publicKey": reality.public_key,
                    "shortId": reality.short_id,
                    "fingerprint": tls_config.fingerprint
                });
            } else {
                settings["tlsSettings"] = tls_settings;
            }
        }
    }
    
    settings
}

fn build_routing(rules: &[RoutingRule]) -> Value {
    let mut routing_rules = Vec::new();
    
    for rule in rules.iter().filter(|r| r.enabled) {
        let outbound_tag = match rule.action {
            RuleAction::Proxy => "proxy",
            RuleAction::Direct => "direct",
            RuleAction::Block => "block",
        };
        
        match &rule.rule_type {
            RuleType::Domain { patterns } => {
                routing_rules.push(json!({
                    "type": "field",
                    "domain": patterns,
                    "outboundTag": outbound_tag
                }));
            }
            RuleType::Ip { cidrs } => {
                routing_rules.push(json!({
                    "type": "field",
                    "ip": cidrs,
                    "outboundTag": outbound_tag
                }));
            }
            RuleType::GeoSite { codes } => {
                for code in codes {
                    routing_rules.push(json!({
                        "type": "field",
                        "domain": [format!("geosite:{}", code)],
                        "outboundTag": outbound_tag
                    }));
                }
            }
            RuleType::GeoIp { codes } => {
                for code in codes {
                    routing_rules.push(json!({
                        "type": "field",
                        "ip": [format!("geoip:{}", code)],
                        "outboundTag": outbound_tag
                    }));
                }
            }
        }
    }
    
    json!({
        "domainStrategy": "IPIfNonMatch",
        "rules": routing_rules
    })
}

pub fn get_routing_presets() -> Vec<(String, Vec<RoutingRule>)> {
    vec![
        (
            "Bypass China".to_string(),
            vec![
                RoutingRule {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: "CN Sites Direct".to_string(),
                    enabled: true,
                    rule_type: RuleType::GeoSite {
                        codes: vec!["cn".to_string()],
                    },
                    action: RuleAction::Direct,
                    priority: 1,
                },
                RoutingRule {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: "CN IPs Direct".to_string(),
                    enabled: true,
                    rule_type: RuleType::GeoIp {
                        codes: vec!["cn".to_string(), "private".to_string()],
                    },
                    action: RuleAction::Direct,
                    priority: 2,
                },
            ],
        ),
        (
            "Global".to_string(),
            vec![RoutingRule {
                id: uuid::Uuid::new_v4().to_string(),
                name: "All Traffic Proxy".to_string(),
                enabled: true,
                rule_type: RuleType::Ip {
                    cidrs: vec!["0.0.0.0/0".to_string()],
                },
                action: RuleAction::Proxy,
                priority: 1,
            }],
        ),
    ]
}
