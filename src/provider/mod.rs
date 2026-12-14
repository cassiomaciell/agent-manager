pub mod antigravity;

use std::path::{Path, PathBuf};

use crate::model::{McpServerItem, PluginItem, SkillItem};

/// Abstraction over an AI coding agent's global skills, MCP servers, and plugins.
pub trait AgentProvider {
    fn skills_dirs(&self) -> Vec<PathBuf>;
    fn mcp_config_path(&self) -> PathBuf;
    fn plugins_dirs(&self) -> Vec<PathBuf>;

    fn list_skills(&self) -> Result<Vec<SkillItem>, String>;
    fn set_skill_enabled(&self, skill_path: &Path, enabled: bool) -> Result<(), String>;

    fn list_mcp_servers(&self) -> Result<Vec<McpServerItem>, String>;
    fn set_mcp_server_enabled(&self, server_name: &str, enabled: bool) -> Result<(), String>;

    fn list_plugins(&self) -> Result<Vec<PluginItem>, String>;
    fn set_plugin_enabled(&self, plugin_id: &str, enabled: bool) -> Result<(), String>;
}
