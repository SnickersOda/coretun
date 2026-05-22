# CoreTun

A modern, cross-platform VPN/Proxy client built with Tauri 2, React, and TypeScript. Supports multiple protocols including VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.

## Features

- **Subscription Management** - Add subscriptions via URL with auto-update
- **Multiple Protocols** - VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, WireGuard
- **Node Management** - Search, filter, latency testing, country flags
- **Connection Modes** - System Proxy, TUN, Manual
- **Routing Rules** - Built-in presets and custom rule editor
- **System Tray** - Quick access and real-time status
- **Multi-language** - Russian and English support

## Installation

### Pre-built Installer

Download the latest version for Windows:

[Download CoreTun Setup](https://github.com/SnickersOda/coretun/releases/latest)

### Build from Source

1. Clone the repository:
```bash
git clone https://github.com/SnickersOda/coretun.git
cd coretun
```

2. Install dependencies:
```bash
pnpm install
```

3. Run in development mode:
```bash
pnpm tauri dev
```

4. Build for production:
```bash
pnpm tauri build
```

## Usage

1. **Add Subscription** - Go to Subscriptions page and add your subscription URL
2. **Select Server** - Choose a server from the list on Dashboard
3. **Connect** - Click the large button to connect
4. **Configure** - Adjust settings in the Settings page

## Supported Subscription Formats

- Clash YAML
- Sing-Box JSON
- V2Ray/Xray JSON
- Base64-encoded node lists
- Plain-text node URIs

## Project Structure

```
coretun/
├── src/              # React frontend
├── src-tauri/        # Rust backend
├── package.json
└── tauri.conf.json
```

## License

MIT License

## Credits

- Built with [Tauri](https://tauri.app/)
- Powered by [Xray-core](https://github.com/XTLS/Xray-core)
