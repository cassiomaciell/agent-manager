use std::path::PathBuf;

/// A globally installed skill managed by an agent provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillItem {
    /// Directory name identifying the skill on disk.
    pub id: String,
    /// Display name parsed from SKILL.md frontmatter (falls back to `id`).
    pub name: String,
    /// Description parsed from SKILL.md frontmatter.
    pub description: String,
    /// Human-readable root label (e.g. `.gemini/config` or `.agents`).
    pub source: String,
    pub enabled: bool,
    /// Current path on disk (active `skills/` or `skills-disabled/`).
    pub path: PathBuf,
}

/// Transport mechanism used by an MCP server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpTransport {
    Stdio { command: String, args: Vec<String> },
    Http { url: String },
    Unknown,
}

impl McpTransport {
    pub fn badge(&self) -> &'static str {
        match self {
            McpTransport::Stdio { .. } => "Stdio",
            McpTransport::Http { .. } => "HTTP",
            McpTransport::Unknown => "Other",
        }
    }

    pub fn summary(&self) -> String {
        match self {
            McpTransport::Stdio { command, args } => {
                if args.is_empty() {
                    command.clone()
                } else {
                    format!("{command} {}", args.join(" "))
                }
            }
            McpTransport::Http { url } => url.clone(),
            McpTransport::Unknown => "Custom configuration".to_string(),
        }
    }
}

/// A globally configured MCP server managed by an agent provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerItem {
    /// Server key inside `mcpServers`.
    pub name: String,
    pub transport: McpTransport,
    /// Active in `mcp_config.json` (false when stashed in `mcp_config.disabled.json` or legacy-disabled).
    pub enabled: bool,
}

/// A globally installed plugin bundle managed by an agent provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginItem {
    /// Install directory name (key used in `config.json` under `plugins`).
    pub id: String,
    /// Display name (`displayName`, falling back to `name` then `id`).
    pub name: String,
    /// Optional version string from `plugin.json`.
    pub version: Option<String>,
    /// Description from `plugin.json`.
    pub description: String,
    /// Human-readable root label (e.g. `.gemini/config` or `.agents`).
    pub source: String,
    /// Number of bundled skills inside `skills/`.
    pub skill_count: usize,
    /// Whether the plugin bundles an `mcp_config.json`.
    pub has_mcp: bool,
    /// Whether the plugin bundles rules in `rules/`.
    pub has_rules: bool,
    /// Whether the plugin bundles `hooks.json`.
    pub has_hooks: bool,
    /// Effective enabled state (`config.json` overrides `plugin.json` `disabled`).
    pub enabled: bool,
    pub path: PathBuf,
}
