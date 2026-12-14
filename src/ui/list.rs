use iced::widget::{Column, Id, button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::app::{Message, SelectedItem, StatusBanner, StatusFilter, Tab};
use crate::model::{McpServerItem, PluginItem, SkillItem};
use crate::ui::icons::{self, Icon};
use crate::ui::{theme, widgets};

pub struct ListViewProps<'a> {
    pub active_tab: Tab,
    pub status_filter: StatusFilter,
    pub search_query: &'a str,
    pub search_input_id: &'a Id,
    pub selected_item: Option<&'a SelectedItem>,
    pub skills: &'a [SkillItem],
    pub mcp_servers: &'a [McpServerItem],
    pub plugins: &'a [PluginItem],
    pub empty_path_hint: String,
    pub status: Option<&'a StatusBanner>,
}

pub fn view<'a>(props: ListViewProps<'a>) -> Element<'a, Message> {
    let (heading, subtitle, total_all, total_active) = match props.active_tab {
        Tab::Skills => (
            "Skills",
            "Global SKILL.md capabilities loaded into agent sessions",
            props.skills.len(),
            props.skills.iter().filter(|s| s.enabled).count(),
        ),
        Tab::McpServers => (
            "MCP Servers",
            "Global Model Context Protocol servers & transports",
            props.mcp_servers.len(),
            props.mcp_servers.iter().filter(|m| m.enabled).count(),
        ),
        Tab::Plugins => (
            "Plugins",
            "Installed plugin bundles with skills, MCPs, rules & hooks",
            props.plugins.len(),
            props.plugins.iter().filter(|p| p.enabled).count(),
        ),
    };
    let total_disabled = total_all.saturating_sub(total_active);

    let header = column![
        row![
            text(heading)
                .font(theme::FONT_UI_SEMIBOLD)
                .size(19)
                .color(theme::TEXT_PRIMARY),
            space::horizontal(),
            text(format!("{total_active} active · {total_all} total"))
                .font(theme::FONT_MONO)
                .size(11.5)
                .color(theme::TEXT_MUTED),
        ]
        .align_y(Alignment::Center),
        text(subtitle)
            .font(theme::FONT_UI)
            .size(12.5)
            .color(theme::TEXT_MUTED),
    ]
    .spacing(3);

    let toolbar = view_toolbar(
        props.active_tab,
        props.status_filter,
        props.search_query,
        props.search_input_id,
        total_all,
        total_active,
        total_disabled,
    );

    let list_body = match props.active_tab {
        Tab::Skills => view_skills_list(
            props.skills,
            props.search_query,
            props.status_filter,
            props.selected_item,
            props.empty_path_hint,
        ),
        Tab::McpServers => view_mcp_list(
            props.mcp_servers,
            props.search_query,
            props.status_filter,
            props.selected_item,
            props.empty_path_hint,
        ),
        Tab::Plugins => view_plugins_list(
            props.plugins,
            props.search_query,
            props.status_filter,
            props.selected_item,
            props.empty_path_hint,
        ),
    };

    let scroll_list = scrollable(list_body)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(theme::thin_scrollbar()))
        .style(theme::thin_scrollable_style);

    let mut main_col = column![header, toolbar, scroll_list]
        .spacing(14)
        .padding(Padding {
            top: 18.0,
            right: 20.0,
            bottom: 16.0,
            left: 22.0,
        })
        .height(Length::Fill)
        .width(Length::Fill);

    if let Some(banner) = props.status {
        main_col = main_col.push(widgets::toast_banner(banner));
    }

    container(main_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::canvas_style)
        .into()
}

fn view_toolbar<'a>(
    active_tab: Tab,
    status_filter: StatusFilter,
    search_query: &'a str,
    search_input_id: &'a Id,
    total_all: usize,
    total_active: usize,
    total_disabled: usize,
) -> Element<'a, Message> {
    let filter_pills = row![
        filter_pill("All", total_all, status_filter, StatusFilter::All),
        filter_pill("Active", total_active, status_filter, StatusFilter::Active),
        filter_pill(
            "Disabled",
            total_disabled,
            status_filter,
            StatusFilter::Disabled,
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let placeholder = match active_tab {
        Tab::Skills => "Search skills...",
        Tab::McpServers => "Search MCP servers...",
        Tab::Plugins => "Search plugins...",
    };

    let input = text_input(placeholder, search_query)
        .id(search_input_id.clone())
        .on_input(Message::SearchChanged)
        .font(theme::FONT_UI)
        .size(12.5)
        .padding(Padding::from([6, 4]))
        .width(Length::Fill)
        .style(theme::bare_search_input_style);

    let trailing: Element<'a, Message> = if search_query.is_empty() {
        widgets::kbd_chip("Ctrl K")
    } else {
        button(icons::render(Icon::Close, 13.0, theme::TEXT_MUTED))
            .padding(Padding::from([3, 3]))
            .style(theme::icon_button_style)
            .on_press(Message::ClearSearch)
            .into()
    };

    let search_box = container(
        row![
            icons::render(Icon::Search, 14.0, theme::TEXT_MUTED),
            input,
            trailing,
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: 2.0,
        right: 8.0,
        bottom: 2.0,
        left: 10.0,
    })
    .width(Length::Fixed(248.0))
    .style(move |_| theme::search_bar_container_style(!search_query.is_empty()));

    row![filter_pills, space::horizontal(), search_box]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
}

fn filter_pill<'a>(
    label: &'a str,
    count: usize,
    current: StatusFilter,
    filter: StatusFilter,
) -> Element<'a, Message> {
    let active = current == filter;
    let content = row![
        text(label)
            .font(if active {
                theme::FONT_UI_SEMIBOLD
            } else {
                theme::FONT_UI_MEDIUM
            })
            .size(12),
        text(count.to_string())
            .font(theme::FONT_MONO)
            .size(11)
            .color(if active {
                theme::TEXT_PRIMARY
            } else {
                theme::TEXT_MUTED
            }),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    button(content)
        .padding(Padding::from([5, 10]))
        .style(move |_, status| theme::filter_pill_style(active, status))
        .on_press(Message::FilterChanged(filter))
        .into()
}

fn view_skills_list<'a>(
    skills: &'a [SkillItem],
    search_query: &'a str,
    status_filter: StatusFilter,
    selected_item: Option<&'a SelectedItem>,
    empty_path_hint: String,
) -> Element<'a, Message> {
    let query = search_query.trim().to_lowercase();
    let filtered: Vec<&SkillItem> = skills
        .iter()
        .filter(|s| status_filter.matches(s.enabled))
        .filter(|s| {
            query.is_empty()
                || s.name.to_lowercase().contains(&query)
                || s.id.to_lowercase().contains(&query)
                || s.source.to_lowercase().contains(&query)
                || s.description.to_lowercase().contains(&query)
        })
        .collect();

    if filtered.is_empty() {
        return empty_state(
            Icon::Sparkles,
            skills.is_empty(),
            search_query,
            status_filter,
            "No global skills installed",
            empty_path_hint,
        );
    }

    let mut list = items_column();

    for skill in filtered {
        let is_selected = matches!(
            selected_item,
            Some(SelectedItem::Skill { source, id }) if source == &skill.source && id == &skill.id
        );
        let enabled = skill.enabled;
        let icon_box = item_icon_box(Icon::Sparkles, theme::ACCENT_INDIGO, enabled);

        let is_dot_agents = skill.source == ".agents";
        let source_badge = container(
            text(&skill.source)
                .font(theme::FONT_MONO)
                .size(10.5)
                .color(if is_dot_agents && enabled {
                    theme::ACCENT_CYAN
                } else {
                    theme::TEXT_MUTED
                }),
        )
        .padding(Padding::from([1, 7]))
        .style(move |t| {
            if is_dot_agents && enabled {
                theme::pill_badge_style(theme::ACCENT_CYAN, 0.11, 0.26)
            } else {
                theme::neutral_pill_style(t)
            }
        });

        let mut title_row = row![
            text(&skill.name)
                .font(theme::FONT_UI_SEMIBOLD)
                .size(13.5)
                .color(if enabled {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                }),
            source_badge,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if skill.id != skill.name {
            title_row = title_row.push(
                text(&skill.id)
                    .font(theme::FONT_MONO)
                    .size(11)
                    .color(theme::TEXT_MUTED),
            );
        }

        let mut text_col = column![title_row].spacing(3).width(Length::Fill);
        if !skill.description.is_empty() {
            text_col = text_col.push(item_description(&skill.description, enabled));
        }

        list = list.push(interactive_item_row(
            icon_box,
            text_col.into(),
            enabled,
            is_selected,
            Message::SelectItem(Some(SelectedItem::Skill {
                source: skill.source.clone(),
                id: skill.id.clone(),
            })),
            Message::ToggleSkill(skill.path.clone(), skill.id.clone(), !enabled),
        ));
    }

    list.into()
}

fn view_mcp_list<'a>(
    servers: &'a [McpServerItem],
    search_query: &'a str,
    status_filter: StatusFilter,
    selected_item: Option<&'a SelectedItem>,
    empty_path_hint: String,
) -> Element<'a, Message> {
    let query = search_query.trim().to_lowercase();
    let filtered: Vec<&McpServerItem> = servers
        .iter()
        .filter(|m| status_filter.matches(m.enabled))
        .filter(|m| {
            query.is_empty()
                || m.name.to_lowercase().contains(&query)
                || m.transport.summary().to_lowercase().contains(&query)
                || m.transport.badge().to_lowercase().contains(&query)
        })
        .collect();

    if filtered.is_empty() {
        return empty_state(
            Icon::Server,
            servers.is_empty(),
            search_query,
            status_filter,
            "No global MCP servers configured",
            empty_path_hint,
        );
    }

    let mut list = items_column();

    for server in filtered {
        let is_selected =
            matches!(selected_item, Some(SelectedItem::McpServer(name)) if name == &server.name);
        let enabled = server.enabled;
        let icon_box = item_icon_box(
            Icon::for_transport(&server.transport),
            theme::ACCENT_CYAN,
            enabled,
        );

        let badge = container(
            text(server.transport.badge())
                .font(theme::FONT_MONO)
                .size(10.5)
                .color(if enabled {
                    theme::ACCENT_CYAN
                } else {
                    theme::TEXT_MUTED
                }),
        )
        .padding(Padding::from([1, 7]))
        .style(move |t| {
            if enabled {
                theme::pill_badge_style(theme::ACCENT_CYAN, 0.11, 0.26)
            } else {
                theme::neutral_pill_style(t)
            }
        });

        let title_row = row![
            text(&server.name)
                .font(theme::FONT_UI_SEMIBOLD)
                .size(13.5)
                .color(if enabled {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                }),
            badge,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let text_col = column![
            title_row,
            text(truncate_one_line(&server.transport.summary(), 140))
                .font(theme::FONT_MONO)
                .size(11.5)
                .width(Length::Fill)
                .wrapping(text::Wrapping::WordOrGlyph)
                .color(if enabled {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_MUTED
                }),
        ]
        .spacing(3)
        .width(Length::Fill);

        list = list.push(interactive_item_row(
            icon_box,
            text_col.into(),
            enabled,
            is_selected,
            Message::SelectItem(Some(SelectedItem::McpServer(server.name.clone()))),
            Message::ToggleMcpServer(server.name.clone(), !enabled),
        ));
    }

    list.into()
}

fn view_plugins_list<'a>(
    plugins: &'a [PluginItem],
    search_query: &'a str,
    status_filter: StatusFilter,
    selected_item: Option<&'a SelectedItem>,
    empty_path_hint: String,
) -> Element<'a, Message> {
    let query = search_query.trim().to_lowercase();
    let filtered: Vec<&PluginItem> = plugins
        .iter()
        .filter(|p| status_filter.matches(p.enabled))
        .filter(|p| {
            query.is_empty()
                || p.name.to_lowercase().contains(&query)
                || p.id.to_lowercase().contains(&query)
                || p.source.to_lowercase().contains(&query)
                || p.description.to_lowercase().contains(&query)
        })
        .collect();

    if filtered.is_empty() {
        return empty_state(
            Icon::Puzzle,
            plugins.is_empty(),
            search_query,
            status_filter,
            "No global plugins installed",
            empty_path_hint,
        );
    }

    let mut list = items_column();

    for plugin in filtered {
        let is_selected =
            matches!(selected_item, Some(SelectedItem::Plugin(id)) if id == &plugin.id);
        let enabled = plugin.enabled;
        let icon_box = item_icon_box(Icon::Puzzle, theme::ACCENT_EMERALD, enabled);

        let mut title_row = row![
            text(&plugin.name)
                .font(theme::FONT_UI_SEMIBOLD)
                .size(13.5)
                .color(if enabled {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                }),
        ]
        .spacing(7)
        .align_y(Alignment::Center);

        if let Some(version) = &plugin.version {
            title_row = title_row.push(
                text(format!("v{version}"))
                    .font(theme::FONT_MONO)
                    .size(11)
                    .color(theme::TEXT_MUTED),
            );
        }

        let summary_tags = plugin_bundle_summary(plugin);
        if !summary_tags.is_empty() {
            title_row = title_row.push(
                container(
                    text(summary_tags)
                        .font(theme::FONT_UI_MEDIUM)
                        .size(10.5)
                        .color(theme::TEXT_SECONDARY),
                )
                .padding(Padding::from([1, 7]))
                .style(theme::neutral_pill_style),
            );
        }

        let mut text_col = column![title_row].spacing(3).width(Length::Fill);
        if !plugin.description.is_empty() {
            text_col = text_col.push(item_description(&plugin.description, enabled));
        }

        list = list.push(interactive_item_row(
            icon_box,
            text_col.into(),
            enabled,
            is_selected,
            Message::SelectItem(Some(SelectedItem::Plugin(plugin.id.clone()))),
            Message::TogglePlugin(plugin.id.clone(), !enabled),
        ));
    }

    list.into()
}

fn interactive_item_row<'a>(
    icon_box: Element<'a, Message>,
    text_col: Element<'a, Message>,
    enabled: bool,
    selected: bool,
    on_select: Message,
    on_toggle: Message,
) -> Element<'a, Message> {
    let select_area = container(
        button(
            row![icon_box, text_col]
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: 11.0,
            right: 10.0,
            bottom: 11.0,
            left: 12.0,
        })
        .style(move |_, status| theme::list_row_button_style(selected, enabled, status))
        .on_press(on_select),
    )
    .width(Length::Fill)
    .clip(true);

    let switch_area = container(
        row![
            widgets::pill_switch(enabled, on_toggle),
            icons::render(
                Icon::ChevronRight,
                14.0,
                if selected {
                    theme::ACCENT_INDIGO
                } else {
                    theme::TEXT_DIM
                }
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: 0.0,
        right: 12.0,
        bottom: 0.0,
        left: 8.0,
    });

    container(
        row![select_area, switch_area]
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .style(move |_| theme::list_row_container_style(selected, enabled))
    .into()
}

fn items_column<'a>() -> Column<'a, Message> {
    column![].spacing(6).padding(Padding {
        top: 2.0,
        right: 10.0,
        bottom: 6.0,
        left: 0.0,
    })
}

fn item_icon_box<'a>(icon: Icon, accent: Color, enabled: bool) -> Element<'a, Message> {
    container(icons::render(
        icon,
        15.0,
        if enabled { accent } else { theme::TEXT_MUTED },
    ))
    .center_x(Length::Fixed(32.0))
    .center_y(Length::Fixed(32.0))
    .style(move |_| theme::icon_badge_style(accent, enabled))
    .into()
}

fn item_description<'a>(description: &str, enabled: bool) -> Element<'a, Message> {
    text(truncate_one_line(description, 110))
        .font(theme::FONT_UI)
        .size(12)
        .width(Length::Fill)
        .wrapping(text::Wrapping::WordOrGlyph)
        .color(if enabled {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_MUTED
        })
        .into()
}

fn empty_state<'a>(
    icon: Icon,
    is_truly_empty: bool,
    search_query: &'a str,
    status_filter: StatusFilter,
    empty_title: &'a str,
    path_hint: String,
) -> Element<'a, Message> {
    let icon_wrap = container(icons::render(icon, 22.0, theme::TEXT_MUTED))
        .center_x(Length::Fixed(48.0))
        .center_y(Length::Fixed(48.0))
        .style(theme::subtle_card_style);

    let mut col = column![icon_wrap]
        .spacing(10)
        .align_x(Alignment::Center);

    if is_truly_empty {
        col = col
            .push(
                text(empty_title)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .size(14)
                    .color(theme::TEXT_PRIMARY),
            )
            .push(
                text(path_hint)
                    .font(theme::FONT_MONO)
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            );
    } else {
        let reason = if !search_query.trim().is_empty() {
            format!("No items match \"{}\"", search_query.trim())
        } else {
            match status_filter {
                StatusFilter::Active => "No active items in this section".to_string(),
                StatusFilter::Disabled => "No disabled items in this section".to_string(),
                StatusFilter::All => empty_title.to_string(),
            }
        };

        col = col
            .push(
                text(reason)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .size(14)
                    .color(theme::TEXT_PRIMARY),
            )
            .push(
                button(
                    text("Reset filters")
                        .font(theme::FONT_UI_MEDIUM)
                        .size(12)
                        .color(theme::TEXT_PRIMARY),
                )
                .padding(Padding::from([6, 12]))
                .style(theme::secondary_button_style)
                .on_press(Message::ResetFilters),
            );
    }

    container(col)
        .width(Length::Fill)
        .padding(Padding::from([48, 24]))
        .center_x(Length::Fill)
        .style(theme::subtle_card_style)
        .into()
}

fn plugin_bundle_summary(plugin: &PluginItem) -> String {
    let mut parts = Vec::new();
    if plugin.skill_count > 0 {
        if plugin.skill_count == 1 {
            parts.push("1 skill".to_string());
        } else {
            parts.push(format!("{} skills", plugin.skill_count));
        }
    }
    if plugin.has_mcp {
        parts.push("MCP".to_string());
    }
    if plugin.has_rules {
        parts.push("Rules".to_string());
    }
    if plugin.has_hooks {
        parts.push("Hooks".to_string());
    }
    parts.join(" · ")
}

fn truncate_one_line(input: &str, max_chars: usize) -> String {
    let single_line = input.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single_line.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}
