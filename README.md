# Agent Manager

A lightweight desktop app built with Rust and [Iced](https://iced.rs/) to enable, disable, and inspect globally installed AI agent **Skills**, **MCP Servers**, and **Plugins**.

## Features

- **Skills** — Toggle global skills in `~/.gemini/config/skills/` and `~/.agents/skills/`
- **MCP Servers** — Enable or stash servers in `~/.gemini/config/mcp_config.json`
- **Plugins** — Toggle installed plugins in `~/.gemini/config/plugins/` and `~/.agents/plugins/` via `~/.gemini/config/config.json`
- **Search, Filters & Inspector** — Filter by `All` / `Active` / `Disabled`, inspect full details, copy paths/commands, and open folders in Explorer
- **Keyboard Shortcuts** — `Ctrl+K` / `Ctrl+F` search, `Ctrl+R` refresh, `1`/`2`/`3` switch tabs, `Esc` clear/close

## Build & Run

```bash
cargo run
```

Release build (outputs `target/release/AgentManager.exe`):

```bash
cargo build --release
```

## License

Licensed under the [MIT License](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled font and icon notices.
