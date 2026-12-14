use iced::font;
use iced::theme::Palette;
use iced::widget::{button, container, rule, scrollable, text_input};
use iced::{Border, Color, Font, Shadow, Theme, Vector};

// Embedded font bytes (Inter + JetBrains Mono, SIL OFL)
pub const INTER_REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
pub const INTER_MEDIUM_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-Medium.ttf");
pub const INTER_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
pub const JETBRAINS_MONO_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf");

pub const FONT_UI: Font = Font {
    family: font::Family::Name("Inter"),
    weight: font::Weight::Normal,
    stretch: font::Stretch::Normal,
    style: font::Style::Normal,
};

pub const FONT_UI_MEDIUM: Font = Font {
    weight: font::Weight::Medium,
    ..FONT_UI
};

pub const FONT_UI_SEMIBOLD: Font = Font {
    weight: font::Weight::Semibold,
    ..FONT_UI
};

pub const FONT_MONO: Font = Font {
    family: font::Family::Name("JetBrains Mono"),
    weight: font::Weight::Normal,
    stretch: font::Stretch::Normal,
    style: font::Style::Normal,
};

pub const BG_CHROME: Color = Color::from_rgb(0.043, 0.047, 0.059); // #0B0C0F (titlebar, sidebar)
pub const BG_CANVAS: Color = Color::from_rgb(0.067, 0.071, 0.086); // #111216 (main workspace)
pub const BG_PANEL: Color = Color::from_rgb(0.078, 0.086, 0.106); // #14161B (inspector, elevated cards)
pub const BG_ELEVATED: Color = Color::from_rgb(0.114, 0.122, 0.149); // #1D1F26
pub const BG_ROW_HOVER: Color = Color::from_rgb(0.098, 0.106, 0.133); // #191B22
pub const BG_INPUT: Color = Color::from_rgb(0.055, 0.063, 0.078); // #0E1014
pub const BG_TRACK_OFF: Color = Color::from_rgb(0.137, 0.149, 0.188); // #232630

pub const BORDER_HAIRLINE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.065);
pub const BORDER_STRONG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.13);

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.953, 0.957, 0.965); // #F3F4F6
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.612, 0.639, 0.686); // #9CA3AF
pub const TEXT_MUTED: Color = Color::from_rgb(0.420, 0.447, 0.502); // #6B7280
pub const TEXT_DIM: Color = Color::from_rgb(0.310, 0.333, 0.380); // #4F5561

pub const ACCENT_INDIGO: Color = Color::from_rgb(0.388, 0.400, 0.945); // #6366F1
pub const ACCENT_INDIGO_HOVER: Color = Color::from_rgb(0.467, 0.478, 0.980); // #777AFA
pub const ACCENT_EMERALD: Color = Color::from_rgb(0.204, 0.827, 0.600); // #34D399
pub const ACCENT_CYAN: Color = Color::from_rgb(0.220, 0.741, 0.973); // #38BDF8
pub const ACCENT_AMBER: Color = Color::from_rgb(0.984, 0.749, 0.141); // #FBBF24
pub const ACCENT_ROSE: Color = Color::from_rgb(0.973, 0.443, 0.443); // #F87171

pub fn app_theme() -> Theme {
    Theme::custom(
        "Agent Manager Obsidian".to_string(),
        Palette {
            background: BG_CANVAS,
            text: TEXT_PRIMARY,
            primary: ACCENT_INDIGO,
            success: ACCENT_EMERALD,
            warning: ACCENT_AMBER,
            danger: ACCENT_ROSE,
        },
    )
}

pub fn sidebar_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_CHROME.into()),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn canvas_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_CANVAS.into()),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn inspector_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PANEL.into()),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn hairline_rule_style(_: &Theme) -> rule::Style {
    rule::Style {
        color: BORDER_HAIRLINE,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub fn subtle_card_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_PANEL.into()),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn code_block_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG_INPUT.into()),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn icon_badge_style(tint: Color, active: bool) -> container::Style {
    let (bg, border) = if active {
        (
            Color { a: 0.13, ..tint },
            Color { a: 0.24, ..tint },
        )
    } else {
        (
            Color::from_rgba(1.0, 1.0, 1.0, 0.03),
            BORDER_HAIRLINE,
        )
    };

    container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn pill_badge_style(tint: Color, alpha_bg: f32, alpha_border: f32) -> container::Style {
    container::Style {
        background: Some(Color { a: alpha_bg, ..tint }.into()),
        border: Border {
            color: Color {
                a: alpha_border,
                ..tint
            },
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn neutral_pill_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.045).into()),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn kbd_chip_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.05).into()),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 5.0.into(),
        },
        ..Default::default()
    }
}

pub fn search_bar_container_style(focused_hint: bool) -> container::Style {
    container::Style {
        background: Some(BG_INPUT.into()),
        border: Border {
            color: if focused_hint {
                Color {
                    a: 0.65,
                    ..ACCENT_INDIGO
                }
            } else {
                BORDER_STRONG
            },
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn bare_search_input_style(_: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: TEXT_MUTED,
        placeholder: TEXT_MUTED,
        value: TEXT_PRIMARY,
        selection: Color {
            a: 0.35,
            ..ACCENT_INDIGO
        },
    }
}

pub fn sidebar_nav_style(active: bool, status: button::Status) -> button::Style {
    let (bg, border, text_color) = if active {
        (
            Color::from_rgba(1.0, 1.0, 1.0, 0.065),
            BORDER_HAIRLINE,
            TEXT_PRIMARY,
        )
    } else {
        match status {
            button::Status::Hovered => (
                Color::from_rgba(1.0, 1.0, 1.0, 0.035),
                Color::TRANSPARENT,
                TEXT_PRIMARY,
            ),
            button::Status::Pressed => (
                Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                Color::TRANSPARENT,
                TEXT_PRIMARY,
            ),
            _ => (Color::TRANSPARENT, Color::TRANSPARENT, TEXT_SECONDARY),
        }
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn filter_pill_style(active: bool, status: button::Status) -> button::Style {
    let (bg, border, text_color) = if active {
        (
            Color {
                a: 0.16,
                ..ACCENT_INDIGO
            },
            Color {
                a: 0.40,
                ..ACCENT_INDIGO
            },
            TEXT_PRIMARY,
        )
    } else {
        match status {
            button::Status::Hovered => (
                Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                BORDER_STRONG,
                TEXT_PRIMARY,
            ),
            _ => (Color::TRANSPARENT, BORDER_HAIRLINE, TEXT_SECONDARY),
        }
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: 7.0.into(),
        },
        ..Default::default()
    }
}

pub fn list_row_container_style(selected: bool, enabled: bool) -> container::Style {
    let (bg, border) = if selected {
        (
            Color {
                a: 0.07,
                ..ACCENT_INDIGO
            },
            Color {
                a: 0.35,
                ..ACCENT_INDIGO
            },
        )
    } else {
        (
            if enabled {
                BG_PANEL
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.018)
            },
            BORDER_HAIRLINE,
        )
    };

    container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn list_row_button_style(selected: bool, enabled: bool, status: button::Status) -> button::Style {
    let (bg, border) = if selected {
        (
            Color {
                a: 0.10,
                ..ACCENT_INDIGO
            },
            Color {
                a: 0.45,
                ..ACCENT_INDIGO
            },
        )
    } else {
        match status {
            button::Status::Hovered => (BG_ROW_HOVER, BORDER_STRONG),
            button::Status::Pressed => (BG_ELEVATED, BORDER_STRONG),
            _ => (
                if enabled {
                    BG_PANEL
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.018)
                },
                BORDER_HAIRLINE,
            ),
        }
    };

    button::Style {
        background: Some(bg.into()),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_button_style(_: &Theme, status: button::Status) -> button::Style {
    let (bg, border, text_color) = match status {
        button::Status::Hovered => (BG_ELEVATED, BORDER_STRONG, TEXT_PRIMARY),
        button::Status::Pressed => (BG_INPUT, ACCENT_INDIGO, TEXT_PRIMARY),
        _ => (
            Color::from_rgba(1.0, 1.0, 1.0, 0.035),
            BORDER_HAIRLINE,
            TEXT_SECONDARY,
        ),
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: 7.0.into(),
        },
        ..Default::default()
    }
}

pub fn icon_button_style(_: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgba(1.0, 1.0, 1.0, 0.07),
        button::Status::Pressed => Color::from_rgba(1.0, 1.0, 1.0, 0.11),
        _ => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(bg.into()),
        text_color: TEXT_SECONDARY,
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn pill_switch_button_style(enabled: bool, status: button::Status) -> button::Style {
    let is_hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (bg, border_color) = if enabled {
        (
            if is_hovered {
                ACCENT_INDIGO_HOVER
            } else {
                ACCENT_INDIGO
            },
            Color {
                a: 0.55,
                ..ACCENT_INDIGO_HOVER
            },
        )
    } else {
        (
            if is_hovered {
                Color::from_rgb(0.184, 0.200, 0.251)
            } else {
                BG_TRACK_OFF
            },
            if is_hovered {
                BORDER_STRONG
            } else {
                BORDER_HAIRLINE
            },
        )
    };

    button::Style {
        background: Some(bg.into()),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: if enabled {
            Shadow {
                color: Color {
                    a: 0.28,
                    ..ACCENT_INDIGO
                },
                offset: Vector::new(0.0, 1.0),
                blur_radius: 6.0,
            }
        } else {
            Shadow::default()
        },
        ..Default::default()
    }
}

pub fn toast_style(is_error: bool) -> container::Style {
    let accent = if is_error { ACCENT_ROSE } else { ACCENT_EMERALD };
    container::Style {
        background: Some(BG_ELEVATED.into()),
        border: Border {
            color: Color { a: 0.35, ..accent },
            width: 1.0,
            radius: 9.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..Default::default()
    }
}

pub fn thin_scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    style.container = container::Style::default();

    let scroller_color = match status {
        scrollable::Status::Active { .. } => Color::from_rgba(1.0, 1.0, 1.0, 0.10),
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered,
            is_horizontal_scrollbar_hovered,
            ..
        } => {
            if is_vertical_scrollbar_hovered || is_horizontal_scrollbar_hovered {
                Color::from_rgba(1.0, 1.0, 1.0, 0.28)
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.16)
            }
        }
        scrollable::Status::Dragged { .. } => Color::from_rgba(1.0, 1.0, 1.0, 0.36),
    };

    let rail_border = Border {
        radius: 999.0.into(),
        width: 0.0,
        color: Color::TRANSPARENT,
    };

    style.vertical_rail.background = None;
    style.vertical_rail.border = Border::default();
    style.vertical_rail.scroller.background = scroller_color.into();
    style.vertical_rail.scroller.border = rail_border;

    style.horizontal_rail.background = None;
    style.horizontal_rail.border = Border::default();
    style.horizontal_rail.scroller.background = scroller_color.into();
    style.horizontal_rail.scroller.border = rail_border;

    style
}

pub fn thin_scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new()
        .width(6)
        .scroller_width(5)
        .margin(2)
}
