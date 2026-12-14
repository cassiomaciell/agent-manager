use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::model::{McpServerItem, McpTransport, PluginItem, SkillItem};
use crate::provider::AgentProvider;

/// Manages globally installed Antigravity skills (`~/.gemini/config/skills/` and `~/.agents/skills/`),
/// MCP servers (`~/.gemini/config/mcp_config.json`), and plugins (`~/.gemini/config/plugins/` and `~/.agents/plugins/`).
#[derive(Debug, Clone)]
pub struct AntigravityProvider {
    config_root: PathBuf,
    agents_root: Option<PathBuf>,
}

impl AntigravityProvider {
    /// Creates a provider rooted at `~/.gemini/config` and `~/.agents`.
    pub fn new() -> Result<Self, String> {
        let home = dirs::home_dir()
            .ok_or_else(|| "Could not determine user home directory".to_string())?;
        Ok(Self::with_roots(
            home.join(".gemini").join("config"),
            Some(home.join(".agents")),
        ))
    }

    /// Creates a provider rooted at an explicit config directory (useful for tests).
    #[cfg(test)]
    pub fn with_config_root(config_root: PathBuf) -> Self {
        Self::with_roots(config_root, None)
    }

    /// Creates a provider with explicit `~/.gemini/config` and optional `~/.agents` roots.
    pub fn with_roots(config_root: PathBuf, agents_root: Option<PathBuf>) -> Self {
        Self {
            config_root,
            agents_root,
        }
    }

    fn skill_roots(&self) -> Vec<(&'static str, &Path)> {
        let mut roots = vec![(".gemini/config", self.config_root.as_path())];
        if let Some(agents_root) = &self.agents_root {
            roots.push((".agents", agents_root.as_path()));
        }
        roots
    }

    #[cfg(test)]
    pub fn skills_dir(&self) -> PathBuf {
        self.config_root.join("skills")
    }

    #[cfg(test)]
    pub fn disabled_skills_dir(&self) -> PathBuf {
        self.config_root.join("skills-disabled")
    }

    #[cfg(test)]
    pub fn plugins_dir(&self) -> PathBuf {
        self.config_root.join("plugins")
    }

    pub fn disabled_mcp_config_path(&self) -> PathBuf {
        self.config_root.join("mcp_config.disabled.json")
    }

    pub fn config_json_path(&self) -> PathBuf {
        self.config_root.join("config.json")
    }

    fn read_plugin_overrides(&self) -> Result<HashMap<String, bool>, String> {
        let config_path = self.config_json_path();
        if !config_path.exists() {
            return Ok(HashMap::new());
        }

        let raw = fs::read_to_string(&config_path)
            .map_err(|err| format!("Failed to read {}: {err}", config_path.display()))?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(HashMap::new());
        }

        let root: Value = serde_json::from_str(trimmed)
            .map_err(|err| format!("Invalid JSON in {}: {err}", config_path.display()))?;

        let mut overrides = HashMap::new();
        if let Some(plugins) = root.get("plugins").and_then(Value::as_object) {
            for (dir_name, entry) in plugins {
                if let Some(enabled) = entry.get("enabled").and_then(Value::as_bool) {
                    overrides.insert(dir_name.clone(), enabled);
                }
            }
        }

        Ok(overrides)
    }

    fn scan_skills_dir(dir: &Path, source: &str, enabled: bool) -> Result<Vec<SkillItem>, String> {
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let entries = fs::read_dir(dir)
            .map_err(|err| format!("Failed to read {}: {err}", dir.display()))?;

        let mut items = Vec::new();
        for entry in entries {
            let entry =
                entry.map_err(|err| format!("Failed to read entry in {}: {err}", dir.display()))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let skill_md = path.join("SKILL.md");
            if !skill_md.is_file() {
                continue;
            }

            let id = entry.file_name().to_string_lossy().into_owned();
            let content = fs::read_to_string(&skill_md).unwrap_or_default();
            let (parsed_name, parsed_desc) = parse_skill_frontmatter(&content);

            items.push(SkillItem {
                name: parsed_name.unwrap_or_else(|| id.clone()),
                description: parsed_desc.unwrap_or_default(),
                source: source.to_string(),
                id,
                enabled,
                path,
            });
        }

        Ok(items)
    }
}

impl AgentProvider for AntigravityProvider {
    fn skills_dirs(&self) -> Vec<PathBuf> {
        self.skill_roots()
            .into_iter()
            .map(|(_, root)| root.join("skills"))
            .collect()
    }

    fn mcp_config_path(&self) -> PathBuf {
        self.config_root.join("mcp_config.json")
    }

    fn plugins_dirs(&self) -> Vec<PathBuf> {
        self.skill_roots()
            .into_iter()
            .map(|(_, root)| root.join("plugins"))
            .collect()
    }

    fn list_skills(&self) -> Result<Vec<SkillItem>, String> {
        let mut skills = Vec::new();
        for (label, root) in self.skill_roots() {
            skills.extend(Self::scan_skills_dir(&root.join("skills"), label, true)?);
            skills.extend(Self::scan_skills_dir(
                &root.join("skills-disabled"),
                label,
                false,
            )?);
        }
        skills.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.source.cmp(&b.source))
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(skills)
    }

    fn set_skill_enabled(&self, skill_path: &Path, enabled: bool) -> Result<(), String> {
        let skill_id = skill_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| format!("Invalid skill path: {}", skill_path.display()))?;
        validate_skill_id(&skill_id)?;

        let parent = skill_path
            .parent()
            .ok_or_else(|| format!("Invalid skill path: {}", skill_path.display()))?;

        // Match the skill's current parent against our known roots (`skills` or `skills-disabled`).
        let matched_root = self
            .skill_roots()
            .into_iter()
            .map(|(_, root)| root)
            .find(|root| parent == root.join("skills") || parent == root.join("skills-disabled"))
            .ok_or_else(|| {
                format!(
                    "Skill path {} is outside managed skill roots",
                    skill_path.display()
                )
            })?;

        let (src_dir, dst_dir) = if enabled {
            (
                matched_root.join("skills-disabled"),
                matched_root.join("skills"),
            )
        } else {
            (
                matched_root.join("skills"),
                matched_root.join("skills-disabled"),
            )
        };

        let src_path = src_dir.join(&skill_id);
        let dst_path = dst_dir.join(&skill_id);

        if !src_path.exists() {
            if dst_path.exists() {
                return Ok(());
            }
            return Err(format!(
                "Skill \"{skill_id}\" not found at {}",
                src_path.display()
            ));
        }

        if dst_path.exists() {
            return Err(format!(
                "Destination already exists at {}; resolve the duplicate manually",
                dst_path.display()
            ));
        }

        fs::create_dir_all(&dst_dir)
            .map_err(|err| format!("Failed to create {}: {err}", dst_dir.display()))?;

        fs::rename(&src_path, &dst_path).map_err(|err| {
            format!(
                "Failed to move skill \"{skill_id}\" from {} to {}: {err}",
                src_path.display(),
                dst_path.display()
            )
        })
    }

    fn list_mcp_servers(&self) -> Result<Vec<McpServerItem>, String> {
        let mut items = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for (name, cfg) in read_mcp_servers_map(&self.mcp_config_path())? {
            let Some(obj) = cfg.as_object() else {
                continue;
            };
            let legacy_disabled = obj
                .get("disabled")
                .and_then(Value::as_bool)
                .unwrap_or(false);

            seen.insert(name.clone());
            items.push(McpServerItem {
                name,
                transport: parse_mcp_transport(obj),
                enabled: !legacy_disabled,
            });
        }

        for (name, cfg) in read_mcp_servers_map(&self.disabled_mcp_config_path())? {
            if seen.contains(&name) {
                continue;
            }
            let Some(obj) = cfg.as_object() else {
                continue;
            };
            items.push(McpServerItem {
                name,
                transport: parse_mcp_transport(obj),
                enabled: false,
            });
        }

        Ok(items)
    }

    fn set_mcp_server_enabled(&self, server_name: &str, enabled: bool) -> Result<(), String> {
        let active_path = self.mcp_config_path();
        let disabled_path = self.disabled_mcp_config_path();

        let mut active_root = read_json_object_or_default(&active_path)?;
        let mut disabled_root = read_json_object_or_default(&disabled_path)?;

        if enabled {
            // Re-enable: move from mcp_config.disabled.json back into mcp_config.json.
            if let Some(mut entry) = remove_mcp_server_entry(&mut disabled_root, server_name) {
                if let Some(obj) = entry.as_object_mut() {
                    obj.shift_remove("disabled");
                }
                insert_mcp_server_entry(&mut active_root, server_name, entry);
                write_json_pretty(&active_path, &active_root)?;
                write_or_cleanup_disabled_mcp(&disabled_path, &disabled_root)?;
                return Ok(());
            }

            // Fallback: handle legacy `"disabled": true` entries still in mcp_config.json.
            if let Some(obj) = active_root
                .get_mut("mcpServers")
                .and_then(Value::as_object_mut)
                .and_then(|s| s.get_mut(server_name))
                .and_then(Value::as_object_mut)
            {
                obj.shift_remove("disabled");
                write_json_pretty(&active_path, &active_root)?;
                return Ok(());
            }

            Err(format!(
                "MCP server \"{server_name}\" not found in {} or {}",
                active_path.display(),
                disabled_path.display()
            ))
        } else {
            // Disable: completely remove from mcp_config.json and stash in mcp_config.disabled.json.
            if let Some(mut entry) = remove_mcp_server_entry(&mut active_root, server_name) {
                if let Some(obj) = entry.as_object_mut() {
                    obj.shift_remove("disabled");
                }
                insert_mcp_server_entry(&mut disabled_root, server_name, entry);
                write_json_pretty(&disabled_path, &disabled_root)?;
                write_json_pretty(&active_path, &active_root)?;
                return Ok(());
            }

            // Already stashed in mcp_config.disabled.json -> idempotent success.
            if disabled_root
                .get("mcpServers")
                .and_then(Value::as_object)
                .is_some_and(|s| s.contains_key(server_name))
            {
                return Ok(());
            }

            Err(format!(
                "MCP server \"{server_name}\" not found in {}",
                active_path.display()
            ))
        }
    }

    fn list_plugins(&self) -> Result<Vec<PluginItem>, String> {
        let overrides = self.read_plugin_overrides()?;
        let mut items = Vec::new();

        for (label, root) in self.skill_roots() {
            let plugins_dir = root.join("plugins");
            if !plugins_dir.exists() {
                continue;
            }

            let entries = fs::read_dir(&plugins_dir)
                .map_err(|err| format!("Failed to read {}: {err}", plugins_dir.display()))?;

            for entry in entries {
                let entry = entry.map_err(|err| {
                    format!("Failed to read entry in {}: {err}", plugins_dir.display())
                })?;
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }

                let Some(manifest_path) = find_plugin_manifest(&path) else {
                    continue;
                };

                let id = entry.file_name().to_string_lossy().into_owned();
                let raw = fs::read_to_string(&manifest_path).unwrap_or_default();
                let manifest: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);

                let display_name = manifest
                    .get("displayName")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| {
                        manifest
                            .get("name")
                            .and_then(Value::as_str)
                            .filter(|s| !s.trim().is_empty())
                    })
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| id.clone());

                let version = manifest
                    .get("version")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(ToOwned::to_owned);

                let description = manifest
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();

                let default_disabled = manifest
                    .get("disabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);

                let enabled = overrides.get(&id).copied().unwrap_or(!default_disabled);

                let skill_count = count_skills_in_dir(&path.join("skills"));
                let has_mcp = path.join("mcp_config.json").is_file();
                let has_hooks = path.join("hooks.json").is_file();
                let has_rules = has_any_file(&path.join("rules"));

                items.push(PluginItem {
                    id,
                    name: display_name,
                    version,
                    description,
                    source: label.to_string(),
                    skill_count,
                    has_mcp,
                    has_rules,
                    has_hooks,
                    enabled,
                    path,
                });
            }
        }

        items.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.source.cmp(&b.source))
                .then_with(|| a.id.cmp(&b.id))
        });

        Ok(items)
    }

    fn set_plugin_enabled(&self, plugin_id: &str, enabled: bool) -> Result<(), String> {
        validate_skill_id(plugin_id)?;

        let exists = self.plugins_dirs().into_iter().any(|dir| {
            let candidate = dir.join(plugin_id);
            candidate.is_dir() && find_plugin_manifest(&candidate).is_some()
        });
        if !exists {
            return Err(format!(
                "Plugin \"{plugin_id}\" not found in managed plugin directories"
            ));
        }

        let config_path = self.config_json_path();
        let mut root: Value = if config_path.exists() {
            let raw = fs::read_to_string(&config_path)
                .map_err(|err| format!("Failed to read {}: {err}", config_path.display()))?;
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Value::Object(Map::new())
            } else {
                serde_json::from_str(trimmed)
                    .map_err(|err| format!("Invalid JSON in {}: {err}", config_path.display()))?
            }
        } else {
            Value::Object(Map::new())
        };

        let root_obj = root
            .as_object_mut()
            .ok_or_else(|| format!("{} root must be a JSON object", config_path.display()))?;

        let plugins_val = root_obj
            .entry("plugins".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !plugins_val.is_object() {
            *plugins_val = Value::Object(Map::new());
        }

        let plugins_obj = plugins_val.as_object_mut().expect("ensured object");
        let entry_val = plugins_obj
            .entry(plugin_id.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry_val.is_object() {
            *entry_val = Value::Object(Map::new());
        }

        entry_val
            .as_object_mut()
            .expect("ensured object")
            .insert("enabled".to_string(), Value::Bool(enabled));

        let mut formatted = serde_json::to_string_pretty(&root)
            .map_err(|err| format!("Failed to serialize config.json: {err}"))?;
        formatted.push('\n');

        atomic_write(&config_path, formatted.as_bytes())
    }
}

fn read_json_object_or_default(path: &Path) -> Result<Value, String> {
    if !path.exists() {
        return Ok(Value::Object(Map::new()));
    }
    let raw = fs::read_to_string(path)
        .map_err(|err| format!("Failed to read {}: {err}", path.display()))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    let val: Value = serde_json::from_str(trimmed)
        .map_err(|err| format!("Invalid JSON in {}: {err}", path.display()))?;
    if !val.is_object() {
        return Err(format!("{} root must be a JSON object", path.display()));
    }
    Ok(val)
}

fn read_mcp_servers_map(path: &Path) -> Result<Map<String, Value>, String> {
    let root = read_json_object_or_default(path)?;
    Ok(root
        .get("mcpServers")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default())
}

fn parse_mcp_transport(obj: &Map<String, Value>) -> McpTransport {
    if let Some(command) = obj.get("command").and_then(Value::as_str) {
        let args = obj
            .get("args")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        McpTransport::Stdio {
            command: command.to_string(),
            args,
        }
    } else if let Some(url) = obj
        .get("url")
        .or_else(|| obj.get("serverUrl"))
        .and_then(Value::as_str)
    {
        McpTransport::Http {
            url: url.to_string(),
        }
    } else {
        McpTransport::Unknown
    }
}

fn remove_mcp_server_entry(root: &mut Value, server_name: &str) -> Option<Value> {
    root.get_mut("mcpServers")
        .and_then(Value::as_object_mut)
        .and_then(|servers| servers.shift_remove(server_name))
}

fn insert_mcp_server_entry(root: &mut Value, server_name: &str, entry: Value) {
    let root_obj = root.as_object_mut().expect("root is object");
    let servers_val = root_obj
        .entry("mcpServers".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !servers_val.is_object() {
        *servers_val = Value::Object(Map::new());
    }
    servers_val
        .as_object_mut()
        .expect("ensured object")
        .insert(server_name.to_string(), entry);
}

fn write_json_pretty(path: &Path, root: &Value) -> Result<(), String> {
    let mut formatted = serde_json::to_string_pretty(root)
        .map_err(|err| format!("Failed to serialize {}: {err}", path.display()))?;
    formatted.push('\n');
    atomic_write(path, formatted.as_bytes())
}

fn write_or_cleanup_disabled_mcp(path: &Path, root: &Value) -> Result<(), String> {
    let is_empty = root
        .get("mcpServers")
        .and_then(Value::as_object)
        .is_none_or(Map::is_empty);

    if is_empty {
        if path.exists() {
            fs::remove_file(path)
                .map_err(|err| format!("Failed to remove empty {}: {err}", path.display()))?;
        }
        Ok(())
    } else {
        write_json_pretty(path, root)
    }
}

fn find_plugin_manifest(plugin_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        plugin_dir.join("plugin.json"),
        plugin_dir.join(".antigravity-plugin").join("plugin.json"),
        plugin_dir.join(".gemini-plugin").join("plugin.json"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

fn count_skills_in_dir(skills_dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir() && e.path().join("SKILL.md").is_file())
        .count()
}

fn has_any_file(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).next().is_some()
}

fn validate_skill_id(skill_id: &str) -> Result<(), String> {
    if skill_id.is_empty()
        || skill_id == "."
        || skill_id == ".."
        || skill_id.contains('/')
        || skill_id.contains('\\')
    {
        return Err(format!("Invalid skill identifier: \"{skill_id}\""));
    }
    Ok(())
}

/// Writes to a sibling `.tmp` file first so `fs::rename` stays on the same volume for atomic replacement.
fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Cannot resolve parent directory for {}", path.display()))?;
    fs::create_dir_all(parent)
        .map_err(|err| format!("Failed to create {}: {err}", parent.display()))?;

    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config".to_string());
    let tmp_path = parent.join(format!(".{file_name}.tmp"));

    fs::write(&tmp_path, content)
        .map_err(|err| format!("Failed to write temporary file {}: {err}", tmp_path.display()))?;

    fs::rename(&tmp_path, path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        format!("Failed to replace {}: {err}", path.display())
    })
}

/// Extracts `name` and `description` from YAML frontmatter in a `SKILL.md` file.
pub fn parse_skill_frontmatter(content: &str) -> (Option<String>, Option<String>) {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut lines = content.lines();

    if lines.next().map(str::trim) != Some("---") {
        return (None, None);
    }

    let mut frontmatter_lines = Vec::new();
    let mut closed = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            closed = true;
            break;
        }
        frontmatter_lines.push(line);
    }

    if !closed {
        return (None, None);
    }

    let mut name = None;
    let mut description = None;
    let mut idx = 0;

    while idx < frontmatter_lines.len() {
        let line = frontmatter_lines[idx];
        // Only inspect top-level keys (no leading indentation).
        if line.starts_with(' ') || line.starts_with('\t') || line.trim().is_empty() {
            idx += 1;
            continue;
        }

        if let Some((key, rest)) = line.split_once(':') {
            let key = key.trim();
            let value_raw = rest.trim();

            if key == "name" || key == "description" {
                let value = if matches!(value_raw, ">" | ">-" | ">+" | "|" | "|-" | "|+") {
                    let is_folded = value_raw.starts_with('>');
                    let mut block_lines = Vec::new();
                    idx += 1;
                    while idx < frontmatter_lines.len() {
                        let next_line = frontmatter_lines[idx];
                        if next_line.starts_with(' ') || next_line.starts_with('\t') {
                            block_lines.push(next_line.trim());
                            idx += 1;
                        } else if next_line.trim().is_empty() {
                            block_lines.push("");
                            idx += 1;
                        } else {
                            break;
                        }
                    }
                    let joined = if is_folded {
                        block_lines
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join(" ")
                    } else {
                        block_lines.join("\n").trim().to_string()
                    };
                    if joined.is_empty() {
                        None
                    } else {
                        Some(joined)
                    }
                } else {
                    idx += 1;
                    let unquoted = unquote_yaml_scalar(value_raw);
                    if unquoted.is_empty() {
                        None
                    } else {
                        Some(unquoted)
                    }
                };

                if key == "name" {
                    name = value;
                } else {
                    description = value;
                }
                continue;
            }
        }

        idx += 1;
    }

    (name, description)
}

fn unquote_yaml_scalar(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn parses_single_line_and_folded_frontmatter() {
        let md = "\
---
name: my-skill
description: >-
  First line of description
  second line of description.
metadata:
  version: \"1\"
---
# Heading
";
        let (name, desc) = parse_skill_frontmatter(md);
        assert_eq!(name.as_deref(), Some("my-skill"));
        assert_eq!(
            desc.as_deref(),
            Some("First line of description second line of description.")
        );
    }

    #[test]
    fn parses_quoted_frontmatter_and_handles_missing_frontmatter() {
        let md = "---\nname: \"quoted-skill\"\ndescription: 'Single quoted'\n---\nBody";
        let (name, desc) = parse_skill_frontmatter(md);
        assert_eq!(name.as_deref(), Some("quoted-skill"));
        assert_eq!(desc.as_deref(), Some("Single quoted"));

        assert_eq!(parse_skill_frontmatter("# No frontmatter"), (None, None));
    }

    #[test]
    fn lists_and_toggles_skills_preserving_contents() {
        let tmp = TempDir::new().unwrap();
        let provider = AntigravityProvider::with_config_root(tmp.path().to_path_buf());

        let skill_dir = provider.skills_dir().join("demo-skill");
        let scripts_dir = skill_dir.join("scripts");
        fs::create_dir_all(&scripts_dir).unwrap();
        fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: Demo Skill\ndescription: Helps with demos.\n---\n",
        )
        .unwrap();
        fs::write(scripts_dir.join("run.sh"), "echo hi").unwrap();

        let skills = provider.list_skills().unwrap();
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].id, "demo-skill");
        assert_eq!(skills[0].name, "Demo Skill");
        assert_eq!(skills[0].description, "Helps with demos.");
        assert!(skills[0].enabled);

        provider.set_skill_enabled(&skills[0].path, false).unwrap();
        assert!(!provider.skills_dir().join("demo-skill").exists());
        assert!(
            provider
                .disabled_skills_dir()
                .join("demo-skill")
                .join("scripts")
                .join("run.sh")
                .exists()
        );

        let skills = provider.list_skills().unwrap();
        assert_eq!(skills.len(), 1);
        assert!(!skills[0].enabled);

        provider.set_skill_enabled(&skills[0].path, true).unwrap();
        assert!(
            provider
                .skills_dir()
                .join("demo-skill")
                .join("scripts")
                .join("run.sh")
                .exists()
        );
        assert!(!provider.disabled_skills_dir().join("demo-skill").exists());
    }

    #[test]
    fn lists_and_toggles_skills_in_dot_agents_folder() {
        let tmp = TempDir::new().unwrap();
        let config_root = tmp.path().join(".gemini").join("config");
        let agents_root = tmp.path().join(".agents");
        let provider =
            AntigravityProvider::with_roots(config_root.clone(), Some(agents_root.clone()));

        let agent_skill = agents_root.join("skills").join("code-simplification");
        fs::create_dir_all(&agent_skill).unwrap();
        fs::write(
            agent_skill.join("SKILL.md"),
            "---\nname: code-simplification\ndescription: Simplifies code.\n---\n",
        )
        .unwrap();

        let skills = provider.list_skills().unwrap();
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].source, ".agents");
        assert!(skills[0].enabled);

        // Disable moves it into ~/.agents/skills-disabled/, not ~/.gemini/config/
        provider.set_skill_enabled(&skills[0].path, false).unwrap();
        assert!(!agents_root.join("skills").join("code-simplification").exists());
        assert!(
            agents_root
                .join("skills-disabled")
                .join("code-simplification")
                .join("SKILL.md")
                .exists()
        );
        assert!(!config_root.join("skills-disabled").exists());

        let skills = provider.list_skills().unwrap();
        assert_eq!(skills.len(), 1);
        assert!(!skills[0].enabled);

        // Re-enable moves it back into ~/.agents/skills/
        provider.set_skill_enabled(&skills[0].path, true).unwrap();
        assert!(
            agents_root
                .join("skills")
                .join("code-simplification")
                .join("SKILL.md")
                .exists()
        );
    }

    #[test]
    fn lists_and_toggles_mcp_servers_by_stashing_out_of_mcp_config() {
        let tmp = TempDir::new().unwrap();
        let provider = AntigravityProvider::with_config_root(tmp.path().to_path_buf());

        let initial_json = r#"{
  "mcpServers": {
    "rea": {
      "command": "node",
      "args": ["rea.mjs", "mcp"],
      "env": {
        "JAVA_HOME": "C:\\jdk"
      },
      "disabledTools": ["dangerous_tool"]
    },
    "remote": {
      "url": "https://example.com/mcp"
    }
  }
}"#;
        fs::write(provider.mcp_config_path(), initial_json).unwrap();

        let servers = provider.list_mcp_servers().unwrap();
        assert_eq!(servers.len(), 2);
        assert_eq!(servers[0].name, "rea");
        assert!(servers[0].enabled);
        assert_eq!(servers[0].transport.badge(), "Stdio");
        assert_eq!(servers[1].name, "remote");
        assert!(servers[1].enabled);
        assert_eq!(servers[1].transport.badge(), "HTTP");

        provider.set_mcp_server_enabled("rea", false).unwrap();

        let active_raw = fs::read_to_string(provider.mcp_config_path()).unwrap();
        let active: Value = serde_json::from_str(&active_raw).unwrap();
        assert!(active["mcpServers"].get("rea").is_none());
        assert!(active["mcpServers"].get("remote").is_some());

        let disabled_raw = fs::read_to_string(provider.disabled_mcp_config_path()).unwrap();
        let disabled: Value = serde_json::from_str(&disabled_raw).unwrap();
        assert_eq!(disabled["mcpServers"]["rea"]["env"]["JAVA_HOME"], "C:\\jdk");
        assert_eq!(
            disabled["mcpServers"]["rea"]["disabledTools"][0],
            "dangerous_tool"
        );

        let servers = provider.list_mcp_servers().unwrap();
        assert_eq!(servers.len(), 2);
        assert!(servers.iter().any(|s| s.name == "remote" && s.enabled));
        assert!(servers.iter().any(|s| s.name == "rea" && !s.enabled));

        provider.set_mcp_server_enabled("rea", true).unwrap();
        assert!(!provider.disabled_mcp_config_path().exists());

        let restored_raw = fs::read_to_string(provider.mcp_config_path()).unwrap();
        let restored: Value = serde_json::from_str(&restored_raw).unwrap();
        assert_eq!(restored["mcpServers"]["rea"]["env"]["JAVA_HOME"], "C:\\jdk");
        assert_eq!(
            restored["mcpServers"]["rea"]["disabledTools"][0],
            "dangerous_tool"
        );
        assert!(restored["mcpServers"]["rea"].get("disabled").is_none());
    }

    #[test]
    fn lists_and_toggles_plugins_via_config_json_preserving_sibling_settings() {
        let tmp = TempDir::new().unwrap();
        let provider = AntigravityProvider::with_config_root(tmp.path().to_path_buf());

        // Plugin 1: enabled by default with skills + MCP + rules
        let p1 = provider.plugins_dir().join("chrome-devtools-plugin");
        fs::create_dir_all(p1.join("skills").join("a11y")).unwrap();
        fs::create_dir_all(p1.join("rules")).unwrap();
        fs::write(
            p1.join("plugin.json"),
            r#"{"name":"chrome-devtools-plugin","displayName":"Chrome DevTools","version":"1.14.0","description":"Browser debugging."}"#,
        )
        .unwrap();
        fs::write(p1.join("skills").join("a11y").join("SKILL.md"), "---\nname: a11y\n---\n")
            .unwrap();
        fs::write(p1.join("mcp_config.json"), "{}").unwrap();
        fs::write(p1.join("rules").join("AGENTS.md"), "# Rules").unwrap();

        // Plugin 2: ships disabled by default with hooks
        let p2 = provider.plugins_dir().join("opt-in-kit");
        fs::create_dir_all(&p2).unwrap();
        fs::write(
            p2.join("plugin.json"),
            r#"{"name":"opt-in-kit","description":"Opt-in hooks.","disabled":true}"#,
        )
        .unwrap();
        fs::write(p2.join("hooks.json"), "{}").unwrap();

        // Existing config.json with sibling settings that must be preserved
        fs::write(
            provider.config_json_path(),
            r#"{
  "userSettings": {
    "theme": "dark"
  }
}"#,
        )
        .unwrap();

        let plugins = provider.list_plugins().unwrap();
        assert_eq!(plugins.len(), 2);
        assert_eq!(plugins[0].id, "chrome-devtools-plugin");
        assert_eq!(plugins[0].name, "Chrome DevTools");
        assert_eq!(plugins[0].version.as_deref(), Some("1.14.0"));
        assert!(plugins[0].enabled);
        assert_eq!(plugins[0].skill_count, 1);
        assert!(plugins[0].has_mcp);
        assert!(plugins[0].has_rules);
        assert!(!plugins[0].has_hooks);

        assert_eq!(plugins[1].id, "opt-in-kit");
        assert!(!plugins[1].enabled);
        assert!(plugins[1].has_hooks);

        provider
            .set_plugin_enabled("chrome-devtools-plugin", false)
            .unwrap();
        provider.set_plugin_enabled("opt-in-kit", true).unwrap();

        let plugins = provider.list_plugins().unwrap();
        assert!(!plugins[0].enabled);
        assert!(plugins[1].enabled);

        let updated_raw = fs::read_to_string(provider.config_json_path()).unwrap();
        let updated: Value = serde_json::from_str(&updated_raw).unwrap();
        assert_eq!(updated["userSettings"]["theme"], "dark");
        assert_eq!(
            updated["plugins"]["chrome-devtools-plugin"]["enabled"],
            false
        );
        assert_eq!(updated["plugins"]["opt-in-kit"]["enabled"], true);
    }
}
