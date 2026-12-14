use std::path::{Path, PathBuf};

use iced::event::{self, Event};
use iced::keyboard::{self, Key, Modifiers};
use iced::widget::{Id, column, operation, row, rule};
use iced::{Element, Length, Subscription, Task, Theme, clipboard, window};

use crate::model::{McpServerItem, PluginItem, SkillItem};
use crate::platform;
use crate::provider::AgentProvider;
use crate::provider::antigravity::AntigravityProvider;
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Skills,
    McpServers,
    Plugins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Active,
    Disabled,
}

impl StatusFilter {
    pub fn matches(self, enabled: bool) -> bool {
        match self {
            StatusFilter::All => true,
            StatusFilter::Active => enabled,
            StatusFilter::Disabled => !enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedItem {
    Skill { source: String, id: String },
    McpServer(String),
    Plugin(String),
}

#[derive(Debug, Clone)]
pub enum StatusBanner {
    Info(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened(window::Id),
    FirstFrame,
    TabSelected(Tab),
    FilterChanged(StatusFilter),
    SearchChanged(String),
    ClearSearch,
    ResetFilters,
    FocusSearch,
    EscapePressed,
    SelectItem(Option<SelectedItem>),
    Refresh,
    DismissStatus,
    ToggleSkill(PathBuf, String, bool),
    ToggleMcpServer(String, bool),
    TogglePlugin(String, bool),
    CopyToClipboard(String, String),
    OpenInExplorer(PathBuf),
}

pub struct AgentManager {
    provider: Option<AntigravityProvider>,
    active_tab: Tab,
    status_filter: StatusFilter,
    search_query: String,
    search_input_id: Id,
    selected_item: Option<SelectedItem>,
    skills: Vec<SkillItem>,
    mcp_servers: Vec<McpServerItem>,
    plugins: Vec<PluginItem>,
    status: Option<StatusBanner>,
    window_id: Option<window::Id>,
    window_revealed: bool,
}

impl AgentManager {
    pub fn boot() -> (Self, Task<Message>) {
        let (provider, status) = match AntigravityProvider::new() {
            Ok(provider) => (Some(provider), None),
            Err(err) => (None, Some(StatusBanner::Error(err))),
        };

        let mut app = Self {
            provider,
            active_tab: Tab::Skills,
            status_filter: StatusFilter::All,
            search_query: String::new(),
            search_input_id: Id::unique(),
            selected_item: None,
            skills: Vec::new(),
            mcp_servers: Vec::new(),
            plugins: Vec::new(),
            status,
            window_id: None,
            window_revealed: false,
        };

        app.reload(false);
        (app, Task::none())
    }

    pub fn title(&self) -> String {
        "Agent Manager".to_string()
    }

    pub fn theme(&self) -> Theme {
        ui::theme::app_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            window::open_events().map(Message::WindowOpened),
            event::listen_with(|event, status, _id| match event {
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    handle_key_shortcut(key, modifiers, status)
                }
                _ => None,
            }),
        ];

        if self.window_id.is_some() && !self.window_revealed {
            subs.push(window::frames().map(|_| Message::FirstFrame));
        }

        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened(id) => {
                self.window_id = Some(id);
                return platform::prepare_native_chrome(id)
                    .chain(window::set_mode(id, window::Mode::Windowed));
            }
            Message::FirstFrame => {
                if !self.window_revealed {
                    self.window_revealed = true;
                    if let Some(id) = self.window_id {
                        return platform::reveal_window(id).chain(window::gain_focus(id));
                    }
                }
            }
            Message::TabSelected(tab) => {
                if self.active_tab != tab {
                    self.active_tab = tab;
                    self.selected_item = None;
                }
            }
            Message::FilterChanged(filter) => {
                self.status_filter = filter;
            }
            Message::SearchChanged(query) => {
                self.search_query = query;
            }
            Message::ClearSearch => {
                self.search_query.clear();
            }
            Message::ResetFilters => {
                self.search_query.clear();
                self.status_filter = StatusFilter::All;
            }
            Message::FocusSearch => {
                return operation::focus(self.search_input_id.clone());
            }
            Message::EscapePressed => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                } else if self.selected_item.is_some() {
                    self.selected_item = None;
                } else if self.status.is_some() {
                    self.status = None;
                }
            }
            Message::SelectItem(item) => {
                self.selected_item = item;
            }
            Message::Refresh => {
                self.reload(true);
            }
            Message::DismissStatus => {
                self.status = None;
            }
            Message::ToggleSkill(skill_path, skill_id, enabled) => {
                self.apply_toggle("skill", &skill_id, enabled, |p| {
                    p.set_skill_enabled(&skill_path, enabled)
                });
            }
            Message::ToggleMcpServer(server_name, enabled) => {
                self.apply_toggle("MCP server", &server_name, enabled, |p| {
                    p.set_mcp_server_enabled(&server_name, enabled)
                });
            }
            Message::TogglePlugin(plugin_id, enabled) => {
                self.apply_toggle("plugin", &plugin_id, enabled, |p| {
                    p.set_plugin_enabled(&plugin_id, enabled)
                });
            }
            Message::CopyToClipboard(value, toast) => {
                self.status = Some(StatusBanner::Info(toast));
                return clipboard::write(value);
            }
            Message::OpenInExplorer(path) => {
                if let Err(err) = open_in_file_manager(&path) {
                    self.status = Some(StatusBanner::Error(err));
                }
            }
        }
        Task::none()
    }

    fn apply_toggle(
        &mut self,
        kind: &str,
        id: &str,
        enabled: bool,
        action: impl FnOnce(&AntigravityProvider) -> Result<(), String>,
    ) {
        let Some(provider) = &self.provider else {
            return;
        };

        match action(provider) {
            Ok(()) => {
                let verb = if enabled { "Enabled" } else { "Disabled" };
                self.status = Some(StatusBanner::Info(format!("{verb} {kind} \"{id}\"")));
                self.reload(false);
            }
            Err(err) => {
                self.status = Some(StatusBanner::Error(err));
            }
        }
    }

    fn reload(&mut self, announce: bool) {
        let Some(provider) = &self.provider else {
            return;
        };

        let mut errors = Vec::new();
        match provider.list_skills() {
            Ok(skills) => self.skills = skills,
            Err(err) => errors.push(err),
        }
        match provider.list_mcp_servers() {
            Ok(servers) => self.mcp_servers = servers,
            Err(err) => errors.push(err),
        }
        match provider.list_plugins() {
            Ok(plugins) => self.plugins = plugins,
            Err(err) => errors.push(err),
        }

        // Clear selection if the selected item no longer exists after reload.
        if let Some(sel) = &self.selected_item {
            let exists = match sel {
                SelectedItem::Skill { source, id } => {
                    self.skills.iter().any(|s| &s.source == source && &s.id == id)
                }
                SelectedItem::McpServer(name) => self.mcp_servers.iter().any(|m| &m.name == name),
                SelectedItem::Plugin(id) => self.plugins.iter().any(|p| &p.id == id),
            };
            if !exists {
                self.selected_item = None;
            }
        }

        if !errors.is_empty() {
            self.status = Some(StatusBanner::Error(errors.join(" | ")));
        } else if announce {
            self.status = Some(StatusBanner::Info(
                "Reloaded configuration from disk".to_string(),
            ));
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let counts = ui::sidebar::SidebarCounts {
            active_skills: self.skills.iter().filter(|s| s.enabled).count(),
            total_skills: self.skills.len(),
            active_mcps: self.mcp_servers.iter().filter(|m| m.enabled).count(),
            total_mcps: self.mcp_servers.len(),
            active_plugins: self.plugins.iter().filter(|p| p.enabled).count(),
            total_plugins: self.plugins.len(),
        };

        let config_root = self
            .provider
            .as_ref()
            .and_then(|p| p.mcp_config_path().parent().map(PathBuf::from));

        let sidebar = ui::sidebar::view(
            self.active_tab,
            counts,
            self.provider.is_some(),
            config_root,
        );

        let empty_path_hint = self
            .provider
            .as_ref()
            .map(|p| match self.active_tab {
                Tab::Skills => p
                    .skills_dirs()
                    .into_iter()
                    .map(|d| d.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n"),
                Tab::McpServers => p.mcp_config_path().display().to_string(),
                Tab::Plugins => p
                    .plugins_dirs()
                    .into_iter()
                    .map(|d| d.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n"),
            })
            .unwrap_or_else(|| "~/.gemini/config\n~/.agents".to_string());

        let inspector_el = self.selected_item.as_ref().and_then(|selected| {
            ui::inspector::view(ui::inspector::InspectorData {
                selected,
                skills: &self.skills,
                mcp_servers: &self.mcp_servers,
                plugins: &self.plugins,
                mcp_config_path: self.provider.as_ref().map(AgentProvider::mcp_config_path),
                disabled_mcp_config_path: self
                    .provider
                    .as_ref()
                    .map(AntigravityProvider::disabled_mcp_config_path),
            })
        });

        let main_list = ui::list::view(ui::list::ListViewProps {
            active_tab: self.active_tab,
            status_filter: self.status_filter,
            search_query: &self.search_query,
            search_input_id: &self.search_input_id,
            selected_item: self.selected_item.as_ref(),
            skills: &self.skills,
            mcp_servers: &self.mcp_servers,
            plugins: &self.plugins,
            empty_path_hint,
            status: self.status.as_ref(),
        });

        let mut workspace_row = row![
            sidebar,
            rule::vertical(1).style(ui::theme::hairline_rule_style),
            main_list,
        ]
        .height(Length::Fill)
        .width(Length::Fill);

        if let Some(inspector_el) = inspector_el {
            workspace_row = workspace_row
                .push(rule::vertical(1).style(ui::theme::hairline_rule_style))
                .push(inspector_el);
        }

        column![
            rule::horizontal(1).style(ui::theme::hairline_rule_style),
            workspace_row,
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

fn handle_key_shortcut(key: Key, modifiers: Modifiers, status: event::Status) -> Option<Message> {
    if modifiers.command()
        && let Key::Character(c) = &key
    {
        match c.as_str() {
            "k" | "K" | "f" | "F" => return Some(Message::FocusSearch),
            "r" | "R" => return Some(Message::Refresh),
            _ => {}
        }
    }

    if key == Key::Named(keyboard::key::Named::Escape) {
        return Some(Message::EscapePressed);
    }

    if status == event::Status::Ignored
        && modifiers.is_empty()
        && let Key::Character(c) = &key
    {
        match c.as_str() {
            "1" => return Some(Message::TabSelected(Tab::Skills)),
            "2" => return Some(Message::TabSelected(Tab::McpServers)),
            "3" => return Some(Message::TabSelected(Tab::Plugins)),
            _ => {}
        }
    }

    None
}

fn open_in_file_manager(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let spawn = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let spawn = std::process::Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawn = std::process::Command::new("xdg-open").arg(path).spawn();

    spawn
        .map(|_| ())
        .map_err(|err| format!("Failed to open {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app() -> AgentManager {
        AgentManager {
            provider: None,
            active_tab: Tab::Skills,
            status_filter: StatusFilter::All,
            search_query: String::new(),
            search_input_id: Id::unique(),
            selected_item: None,
            skills: Vec::new(),
            mcp_servers: Vec::new(),
            plugins: Vec::new(),
            status: None,
            window_id: None,
            window_revealed: true,
        }
    }

    #[test]
    fn status_filter_matches_expected_states() {
        assert!(StatusFilter::All.matches(true));
        assert!(StatusFilter::All.matches(false));
        assert!(StatusFilter::Active.matches(true));
        assert!(!StatusFilter::Active.matches(false));
        assert!(!StatusFilter::Disabled.matches(true));
        assert!(StatusFilter::Disabled.matches(false));
    }

    #[test]
    fn escape_clears_search_then_selection_then_status() {
        let mut app = test_app();
        app.search_query = "git".to_string();
        app.selected_item = Some(SelectedItem::Skill {
            source: ".gemini/config".to_string(),
            id: "git-helper".to_string(),
        });
        app.status = Some(StatusBanner::Info("Copied".to_string()));

        let _ = app.update(Message::EscapePressed);
        assert!(app.search_query.is_empty());
        assert!(app.selected_item.is_some());
        assert!(app.status.is_some());

        let _ = app.update(Message::EscapePressed);
        assert!(app.selected_item.is_none());
        assert!(app.status.is_some());

        let _ = app.update(Message::EscapePressed);
        assert!(app.status.is_none());
    }

    #[test]
    fn reset_filters_clears_query_and_restores_all() {
        let mut app = test_app();
        app.search_query = "mcp".to_string();
        app.status_filter = StatusFilter::Disabled;

        let _ = app.update(Message::ResetFilters);
        assert!(app.search_query.is_empty());
        assert_eq!(app.status_filter, StatusFilter::All);
    }

    #[test]
    fn switching_tabs_clears_selection() {
        let mut app = test_app();
        app.selected_item = Some(SelectedItem::Skill {
            source: ".agents".to_string(),
            id: "demo".to_string(),
        });

        let _ = app.update(Message::TabSelected(Tab::Plugins));
        assert_eq!(app.active_tab, Tab::Plugins);
        assert!(app.selected_item.is_none());
    }
}
