import { invoke } from '@tauri-apps/api/core';

export interface Subscription {
  id: string;
  name: string;
  url: string;
  update_interval: number;
  last_updated: string | null;
  enabled: boolean;
  node_count: number;
}

export interface ProxyNode {
  id: string;
  name: string;
  subscription_id: string | null;
  protocol: any;
  latency: number | null;
  country: string | null;
  country_code: string | null;
}

export interface ConnectionStatus {
  connected: boolean;
  node_id: string | null;
  node_name: string | null;
  mode: 'system' | 'tun' | 'manual';
  uptime: number;
  connected_at: string | null;
}

export interface TrafficStats {
  upload: number;
  download: number;
  upload_speed: number;
  download_speed: number;
}

export interface RoutingRule {
  id: string;
  name: string;
  enabled: boolean;
  rule_type: any;
  action: 'proxy' | 'direct' | 'block';
  priority: number;
}

export interface Settings {
  general: {
    launch_at_startup: boolean;
    minimize_to_tray: boolean;
    language: string;
  };
  proxy: {
    socks5_port: number;
    http_port: number;
    allow_lan: boolean;
    use_system_proxy: boolean;
  };
  connection: {
    auto_connect: boolean;
    reconnect_on_network_change: boolean;
  };
  subscription: {
    update_interval: number;
    use_proxy_for_update: boolean;
  };
  appearance: {
    theme: string;
  };
  advanced: {
    log_level: string;
    custom_core_path: string | null;
  };
}

// Subscription API
export const addSubscription = (name: string, url: string, updateInterval: number) =>
  invoke<Subscription>('add_subscription', { name, url, updateInterval });

export const removeSubscription = (subscriptionId: string) =>
  invoke('remove_subscription', { subscriptionId });

export const updateSubscription = (subscriptionId: string) =>
  invoke<number>('update_subscription', { subscriptionId });

export const getSubscriptions = () => invoke<Subscription[]>('get_subscriptions');

// Node API
export const getNodes = () => invoke<ProxyNode[]>('get_nodes');

export const testNodeLatency = (nodeId: string, timeoutMs: number = 3000) =>
  invoke<number>('test_node_latency', { nodeId, timeoutMs });

export const testAllNodes = (timeoutMs: number = 3000) =>
  invoke<Array<[string, { Ok?: number; Err?: string }]>>('test_all_nodes', { timeoutMs });

export const addManualNode = (uri: string) => invoke<ProxyNode>('add_manual_node', { uri });

export const removeNode = (nodeId: string) => invoke('remove_node', { nodeId });

// Connection API
export const connectNode = (nodeId: string, mode: 'system' | 'tun' | 'manual') =>
  invoke('connect_node', { nodeId, mode });

export const disconnect = () => invoke('disconnect');

export const getConnectionStatus = () => invoke<ConnectionStatus>('get_connection_status');

export const getTrafficStats = () => invoke<TrafficStats>('get_traffic_stats');

// Routing API
export const getRoutingRules = () => invoke<RoutingRule[]>('get_routing_rules');

export const saveRoutingRules = (rules: RoutingRule[]) =>
  invoke('save_routing_rules', { rules });

export const getRoutingPresets = () =>
  invoke<Array<[string, RoutingRule[]]>>('get_routing_presets_cmd');

// Settings API
export const getSettings = () => invoke<Settings>('get_settings');

export const saveSettings = (settings: Settings) => invoke('save_settings', { settings });

// System API
export const setSystemProxy = (httpPort: number) => invoke('set_system_proxy', { httpPort });

export const clearSystemProxy = () => invoke('clear_system_proxy');

export const checkAdminPrivileges = () => invoke<boolean>('check_admin_privileges');

// Core Management API
export const downloadXrayCore = () => invoke<string>('download_xray_core');

export const getXrayVersion = () => invoke<string>('get_xray_version');

export const downloadGeodata = () => invoke('download_geodata');

export const getGeodataInfo = () =>
  invoke<{
    geoip_exists: boolean;
    geosite_exists: boolean;
    geoip_size: number | null;
    geosite_size: number | null;
    last_updated: string | null;
  }>('get_geodata_info');

// Logs API
export const getLogs = () => invoke<string[]>('get_logs');

export const clearLogs = () => invoke('clear_logs');

// IP API
export const getMyIp = () => invoke<any>('get_my_ip');
