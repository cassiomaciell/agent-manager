use std::path::PathBuf;

use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use crate::app::{Message, Tab};
use crate::ui::icons::{self, Icon};
use crate::ui::{theme, widgets};

pub struct SidebarCounts {
    pub active_skills: usize,
    pub total_skills: usize,
    pub active_mcps: usize,
    pub total_mcps: usize,
    pub active_plugins: usize,
    pub total_plugins: usize,
}

pub fn view<'a>(
    active_tab: Tab,
    counts: SidebarCounts,
    is_connected: bool,
    config_root: Option<PathBuf>,
) -> Element<'a, Message> {
    let section_label = text("GLOBAL")
        .font(theme::FONT_UI_SEMIBOLD)
        .size(10)
        .color(theme::TEXT_DIM);

    let nav_items = column![
        nav_item(
            "Skills",
            Icon::Sparkles,
            counts.active_skills,
            counts.total_skills,
            active_tab == Tab::Skills,
            theme::ACCENT_INDIGO,
            Message::TabSelected(Tab::Skills),
        ),
        nav_item(
            "MCP Servers",
            Icon::Server,
            counts.active_mcps,
            counts.total_mcps,
            active_tab == Tab::McpServers,
            theme::ACCENT_CYAN,
            Message::TabSelected(Tab::McpServers),
        ),
        nav_item(
            "Plugins",
            Icon::Puzzle,
            counts.active_plugins,
            counts.total_plugins,
            active_tab == Tab::Plugins,
            theme::ACCENT_EMERALD,
            Message::TabSelected(Tab::Plugins),
        ),
    ]
    .spacing(4);

    let total_active = counts.active_skills + counts.active_mcps + counts.active_plugins;
    let total_items = counts.total_skills + counts.total_mcps + counts.total_plugins;
    let ratio = if total_items == 0 {
        0.0
    } else {
        (total_active as f32 / total_items as f32).clamp(0.0, 1.0)
    };

    let summary_card = view_summary_card(total_active, total_items, ratio);

    let refresh_btn = button(
        row![
            icons::render(Icon::Refresh, 13.5, theme::TEXT_SECONDARY),
            text("Refresh")
                .font(theme::FONT_UI_MEDIUM)
                .size(12.5)
                .color(theme::TEXT_SECONDARY),
            space::horizontal(),
            widgets::kbd_chip("Ctrl R"),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([8, 10]))
    .style(theme::secondary_button_style)
    .on_press(Message::Refresh);

    let mut footer_actions = column![refresh_btn].spacing(6);

    if let Some(root_path) = config_root {
        let open_folder_btn = button(
            row![
                icons::render(Icon::FolderOpen, 13.5, theme::TEXT_SECONDARY),
                text("Config Folder")
                    .font(theme::FONT_UI_MEDIUM)
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from([8, 10]))
        .style(theme::secondary_button_style)
        .on_press(Message::OpenInExplorer(root_path));

        footer_actions = footer_actions.push(open_folder_btn);
    }

    let mut content = column![].spacing(10).padding(Padding::from([14, 12])).height(Length::Fill);

    if !is_connected {
        let disconnected = container(
            row![
                widgets::status_dot(theme::ACCENT_ROSE, 6.5),
                text("Config unavailable")
                    .font(theme::FONT_UI_MEDIUM)
                    .size(12)
                    .color(theme::ACCENT_ROSE),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding(Padding::from([8, 10]))
        .width(Length::Fill)
        .style(|_| theme::pill_badge_style(theme::ACCENT_ROSE, 0.10, 0.25));

        content = content.push(disconnected);
    }

    content = content
        .push(container(section_label).padding(Padding {
            top: 2.0,
            right: 8.0,
            bottom: 2.0,
            left: 10.0,
        }))
        .push(nav_items)
        .push(space::vertical())
        .push(summary_card)
        .push(footer_actions);

    container(content)
        .width(Length::Fixed(218.0))
        .height(Length::Fill)
        .style(theme::sidebar_style)
        .into()
}

fn nav_item<'a>(
    label: &'a str,
    icon: Icon,
    active_count: usize,
    total_count: usize,
    is_active: bool,
    accent: Color,
    on_press: Message,
) -> Element<'a, Message> {
    let accent_bar = container(space::horizontal())
        .width(Length::Fixed(3.0))
        .height(Length::Fixed(16.0))
        .style(move |_| container::Style {
            background: Some(
                if is_active {
                    accent
                } else {
                    Color::TRANSPARENT
                }
                .into(),
            ),
            border: Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let icon_color = if is_active {
        accent
    } else {
        theme::TEXT_MUTED
    };

    let count_text = text(format!("{active_count}/{total_count}"))
        .font(theme::FONT_MONO)
        .size(11)
        .color(if is_active {
            theme::TEXT_PRIMARY
        } else {
            theme::TEXT_MUTED
        });

    let count_pill = container(count_text)
        .padding(Padding::from([2, 6]))
        .style(move |_| container::Style {
            background: Some(
                if is_active {
                    Color { a: 0.18, ..accent }
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.04)
                }
                .into(),
            ),
            border: Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let inner = row![
        accent_bar,
        icons::render(icon, 15.0, icon_color),
        text(label)
            .font(if is_active {
                theme::FONT_UI_SEMIBOLD
            } else {
                theme::FONT_UI_MEDIUM
            })
            .size(13)
            .color(if is_active {
                theme::TEXT_PRIMARY
            } else {
                theme::TEXT_SECONDARY
            }),
        space::horizontal(),
        count_pill,
    ]
    .spacing(9)
    .align_y(Alignment::Center);

    button(inner)
        .width(Length::Fill)
        .padding(Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 6.0,
        })
        .style(move |_, status| theme::sidebar_nav_style(is_active, status))
        .on_press(on_press)
        .into()
}

fn view_summary_card<'a>(
    active: usize,
    total: usize,
    ratio: f32,
) -> Element<'a, Message> {
    let fill_portion = (ratio * 100.0).round() as u16;
    let empty_portion = 100u16.saturating_sub(fill_portion);

    let mut bar_row = row![].width(Length::Fill).height(Length::Fixed(4.0));
    if fill_portion > 0 {
        bar_row = bar_row.push(
            container(space::horizontal())
                .width(Length::FillPortion(fill_portion))
                .height(Length::Fill)
                .style(|_| container::Style {
                    background: Some(theme::ACCENT_INDIGO.into()),
                    border: Border {
                        radius: 999.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
        );
    }
    if empty_portion > 0 {
        bar_row = bar_row.push(
            container(space::horizontal())
                .width(Length::FillPortion(empty_portion))
                .height(Length::Fill),
        );
    }

    let progress_track = container(bar_row)
        .width(Length::Fill)
        .height(Length::Fixed(4.0))
        .style(|_| container::Style {
            background: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.06).into()),
            border: Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    container(
        column![
            row![
                text("Active Globally")
                    .font(theme::FONT_UI_MEDIUM)
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                space::horizontal(),
                text(format!("{active}/{total}"))
                    .font(theme::FONT_MONO)
                    .size(11.5)
                    .color(theme::TEXT_PRIMARY),
            ]
            .align_y(Alignment::Center),
            progress_track,
        ]
        .spacing(8),
    )
    .padding(Padding::from([10, 12]))
    .width(Length::Fill)
    .style(theme::subtle_card_style)
    .into()
}
