use std::path::PathBuf;

use iced::widget::{button, column, container, row, rule, scrollable, space, text};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::app::{Message, SelectedItem};
use crate::model::{McpServerItem, McpTransport, PluginItem, SkillItem};
use crate::ui::icons::{self, Icon};
use crate::ui::{theme, widgets};

pub struct InspectorData<'a> {
    pub selected: &'a SelectedItem,
    pub skills: &'a [SkillItem],
    pub mcp_servers: &'a [McpServerItem],
    pub plugins: &'a [PluginItem],
    pub mcp_config_path: Option<PathBuf>,
    pub disabled_mcp_config_path: Option<PathBuf>,
}

pub fn view<'a>(data: InspectorData<'a>) -> Option<Element<'a, Message>> {
    match data.selected {
        SelectedItem::Skill { source, id } => {
            let skill = data
                .skills
                .iter()
                .find(|s| &s.source == source && &s.id == id)?;
            Some(view_skill_inspector(skill))
        }
        SelectedItem::McpServer(name) => {
            let server = data.mcp_servers.iter().find(|m| &m.name == name)?;
            Some(view_mcp_inspector(
                server,
                data.mcp_config_path,
                data.disabled_mcp_config_path,
            ))
        }
        SelectedItem::Plugin(id) => {
            let plugin = data.plugins.iter().find(|p| &p.id == id)?;
            Some(view_plugin_inspector(plugin))
        }
    }
}

fn view_skill_inspector<'a>(skill: &'a SkillItem) -> Element<'a, Message> {
    let category = format!("Skill · {}", skill.source);
    let header = inspector_header(
        Icon::Sparkles,
        theme::ACCENT_INDIGO,
        &category,
        &skill.name,
        skill.enabled,
    );

    let status_row = status_control_row(
        skill.enabled,
        Message::ToggleSkill(skill.path.clone(), skill.id.clone(), !skill.enabled),
    );

    let mut body = column![status_row].spacing(16);

    if !skill.description.is_empty() {
        body = body.push(section_block(
            "DESCRIPTION",
            text(&skill.description)
                .font(theme::FONT_UI)
                .size(12.5)
                .color(theme::TEXT_SECONDARY)
                .into(),
        ));
    }

    body = body.push(section_block(
        "DIRECTORY ID",
        code_value_box(skill.id.clone(), "Copied skill ID"),
    ));

    let path_str = skill.path.display().to_string();
    body = body.push(section_block(
        "LOCATION",
        column![
            code_value_box(path_str, "Copied skill path"),
            action_button(
                Icon::FolderOpen,
                "Open in Explorer",
                Message::OpenInExplorer(skill.path.clone()),
            ),
        ]
        .spacing(8)
        .into(),
    ));

    inspector_shell(header, body.into())
}

fn view_mcp_inspector<'a>(
    server: &'a McpServerItem,
    active_config: Option<PathBuf>,
    disabled_config: Option<PathBuf>,
) -> Element<'a, Message> {
    let header = inspector_header(
        Icon::for_transport(&server.transport),
        theme::ACCENT_CYAN,
        server.transport.badge(),
        &server.name,
        server.enabled,
    );

    let status_row = status_control_row(
        server.enabled,
        Message::ToggleMcpServer(server.name.clone(), !server.enabled),
    );

    let mut body = column![status_row].spacing(16);

    let transport_label = match server.transport {
        McpTransport::Stdio { .. } => "COMMAND",
        McpTransport::Http { .. } => "ENDPOINT URL",
        McpTransport::Unknown => "CONFIGURATION",
    };

    body = body.push(section_block(
        transport_label,
        code_value_box(server.transport.summary(), "Copied MCP command"),
    ));

    if let McpTransport::Stdio { command, args } = &server.transport {
        let mut detail_col = column![
            kv_line("Executable", command.clone()),
            kv_line("Arguments", args.len().to_string()),
        ]
        .spacing(6);

        if !args.is_empty() {
            detail_col = detail_col.push(
                container(
                    text(args.join("\n"))
                        .font(theme::FONT_MONO)
                        .size(11.5)
                        .width(Length::Fill)
                        .wrapping(text::Wrapping::WordOrGlyph)
                        .color(theme::TEXT_SECONDARY),
                )
                .padding(Padding::from([8, 10]))
                .width(Length::Fill)
                .style(theme::code_block_style),
            );
        }

        body = body.push(section_block("TRANSPORT DETAILS", detail_col.into()));
    }

    let config_file = if server.enabled {
        active_config
    } else {
        disabled_config.or(active_config)
    };

    if let Some(cfg_path) = config_file {
        let parent_dir = cfg_path.parent().map(PathBuf::from);
        let mut cfg_col = column![code_value_box(
            cfg_path.display().to_string(),
            "Copied config path"
        )]
        .spacing(8);

        if let Some(dir) = parent_dir {
            cfg_col = cfg_col.push(action_button(
                Icon::FolderOpen,
                "Open Config Folder",
                Message::OpenInExplorer(dir),
            ));
        }

        body = body.push(section_block("STORED IN", cfg_col.into()));
    }

    inspector_shell(header, body.into())
}

fn view_plugin_inspector<'a>(plugin: &'a PluginItem) -> Element<'a, Message> {
    let subtitle = match &plugin.version {
        Some(v) => format!("Plugin · v{v}"),
        None => "Plugin".to_string(),
    };

    let header = inspector_header(
        Icon::Puzzle,
        theme::ACCENT_EMERALD,
        &subtitle,
        &plugin.name,
        plugin.enabled,
    );

    let status_row = status_control_row(
        plugin.enabled,
        Message::TogglePlugin(plugin.id.clone(), !plugin.enabled),
    );

    let mut body = column![status_row].spacing(16);

    if !plugin.description.is_empty() {
        body = body.push(section_block(
            "DESCRIPTION",
            text(&plugin.description)
                .font(theme::FONT_UI)
                .size(12.5)
                .color(theme::TEXT_SECONDARY)
                .into(),
        ));
    }

    let mut cap_row = row![].spacing(6).align_y(Alignment::Center);
    let mut has_caps = false;

    if plugin.skill_count > 0 {
        let label = if plugin.skill_count == 1 {
            "1 Skill".to_string()
        } else {
            format!("{} Skills", plugin.skill_count)
        };
        cap_row = cap_row.push(capability_chip(label, theme::ACCENT_INDIGO));
        has_caps = true;
    }
    if plugin.has_mcp {
        cap_row = cap_row.push(capability_chip("MCP".to_string(), theme::ACCENT_CYAN));
        has_caps = true;
    }
    if plugin.has_rules {
        cap_row = cap_row.push(capability_chip("Rules".to_string(), theme::ACCENT_AMBER));
        has_caps = true;
    }
    if plugin.has_hooks {
        cap_row = cap_row.push(capability_chip("Hooks".to_string(), theme::ACCENT_EMERALD));
        has_caps = true;
    }

    if has_caps {
        body = body.push(section_block("BUNDLED CAPABILITIES", cap_row.into()));
    }

    body = body.push(section_block(
        "PLUGIN ID",
        code_value_box(plugin.id.clone(), "Copied plugin ID"),
    ));

    body = body.push(section_block(
        "LOCATION",
        column![
            code_value_box(plugin.path.display().to_string(), "Copied plugin path"),
            action_button(
                Icon::FolderOpen,
                "Open in Explorer",
                Message::OpenInExplorer(plugin.path.clone()),
            ),
        ]
        .spacing(8)
        .into(),
    ));

    inspector_shell(header, body.into())
}

fn inspector_shell<'a>(
    header: Element<'a, Message>,
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    let scroll_body = scrollable(
        container(body).padding(Padding {
            top: 14.0,
            right: 16.0,
            bottom: 18.0,
            left: 16.0,
        }),
    )
    .height(Length::Fill)
    .direction(scrollable::Direction::Vertical(theme::thin_scrollbar()))
    .style(theme::thin_scrollable_style);

    let panel = column![
        header,
        rule::horizontal(1).style(theme::hairline_rule_style),
        scroll_body,
    ]
    .height(Length::Fill);

    container(panel)
        .width(Length::Fixed(316.0))
        .height(Length::Fill)
        .style(theme::inspector_style)
        .into()
}

fn inspector_header<'a>(
    icon: Icon,
    accent: Color,
    category: &str,
    title: &'a str,
    enabled: bool,
) -> Element<'a, Message> {
    let icon_box = container(icons::render(
        icon,
        16.0,
        if enabled { accent } else { theme::TEXT_MUTED },
    ))
    .center_x(Length::Fixed(34.0))
    .center_y(Length::Fixed(34.0))
    .style(move |_| theme::icon_badge_style(accent, enabled));

    let close_btn = button(icons::render(Icon::Close, 14.0, theme::TEXT_MUTED))
        .padding(Padding::from([5, 5]))
        .style(theme::icon_button_style)
        .on_press(Message::SelectItem(None));

    let title_col = column![
        text(category.to_string())
            .font(theme::FONT_UI_MEDIUM)
            .size(11)
            .color(theme::TEXT_MUTED),
        text(title)
            .font(theme::FONT_UI_SEMIBOLD)
            .size(14.5)
            .color(theme::TEXT_PRIMARY),
    ]
    .spacing(2)
    .width(Length::Fill);

    container(
        row![icon_box, title_col, close_btn]
            .spacing(10)
            .align_y(Alignment::Center),
    )
    .padding(Padding::from([14, 16]))
    .width(Length::Fill)
    .into()
}

fn status_control_row<'a>(enabled: bool, on_toggle: Message) -> Element<'a, Message> {
    let dot_color = if enabled {
        theme::ACCENT_EMERALD
    } else {
        theme::TEXT_MUTED
    };

    let status_label = if enabled { "Enabled" } else { "Disabled" };

    container(
        row![
            widgets::status_dot(dot_color, 7.0),
            text(status_label)
                .font(theme::FONT_UI_SEMIBOLD)
                .size(12.5)
                .color(if enabled {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                }),
            space::horizontal(),
            widgets::pill_switch(enabled, on_toggle),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([10, 12]))
    .width(Length::Fill)
    .style(theme::code_block_style)
    .into()
}

fn section_block<'a>(label: &'a str, content: Element<'a, Message>) -> Element<'a, Message> {
    column![
        text(label)
            .font(theme::FONT_UI_SEMIBOLD)
            .size(10)
            .color(theme::TEXT_DIM),
        content,
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

fn code_value_box<'a>(value: String, copy_toast: &'static str) -> Element<'a, Message> {
    let copy_btn = button(icons::render(Icon::Copy, 13.0, theme::TEXT_SECONDARY))
        .padding(Padding::from([4, 5]))
        .style(theme::icon_button_style)
        .on_press(Message::CopyToClipboard(
            value.clone(),
            copy_toast.to_string(),
        ));

    container(
        row![
            text(value)
                .font(theme::FONT_MONO)
                .size(11.5)
                .width(Length::Fill)
                .wrapping(text::Wrapping::WordOrGlyph)
                .color(theme::TEXT_SECONDARY),
            copy_btn,
        ]
        .spacing(8)
        .align_y(Alignment::Start),
    )
    .padding(Padding::from([8, 10]))
    .width(Length::Fill)
    .style(theme::code_block_style)
    .into()
}

fn action_button<'a>(
    icon: Icon,
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(
        row![
            icons::render(icon, 13.5, theme::TEXT_SECONDARY),
            text(label)
                .font(theme::FONT_UI_MEDIUM)
                .size(12)
                .color(theme::TEXT_PRIMARY),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([7, 10]))
    .style(theme::secondary_button_style)
    .on_press(on_press)
    .into()
}

fn kv_line<'a>(k: &'a str, v: String) -> Element<'a, Message> {
    row![
        text(k)
            .font(theme::FONT_UI_MEDIUM)
            .size(11.5)
            .color(theme::TEXT_MUTED),
        space::horizontal(),
        text(v)
            .font(theme::FONT_MONO)
            .size(11.5)
            .color(theme::TEXT_PRIMARY),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn capability_chip<'a>(label: String, tint: Color) -> Element<'a, Message> {
    container(
        text(label)
            .font(theme::FONT_UI_MEDIUM)
            .size(11)
            .color(tint),
    )
    .padding(Padding::from([3, 8]))
    .style(move |_| theme::pill_badge_style(tint, 0.12, 0.28))
    .into()
}
