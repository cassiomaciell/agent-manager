use iced::alignment::Horizontal;
use iced::widget::{button, container, row, space, text};
use iced::{Alignment, Border, Color, Element, Length, Padding, Shadow, Vector};

use crate::app::{Message, StatusBanner};
use crate::ui::icons::{self, Icon};
use crate::ui::theme;

/// Crisp vector circle dot (replaces inconsistent Unicode `●` characters).
pub fn status_dot<'a, M: 'a>(color: Color, size: f32) -> Element<'a, M> {
    container(space::horizontal())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Custom pill toggle switch (replaces default Iced toggler).
pub fn pill_switch<'a>(enabled: bool, on_toggle: Message) -> Element<'a, Message> {
    let knob = container(space::horizontal())
        .width(Length::Fixed(14.0))
        .height(Length::Fixed(14.0))
        .style(move |_| container::Style {
            background: Some(
                if enabled {
                    Color::WHITE
                } else {
                    Color::from_rgb(0.68, 0.71, 0.76)
                }
                .into(),
            ),
            border: Border {
                radius: 999.0.into(),
                ..Default::default()
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 2.0,
            },
            ..Default::default()
        });

    let track_inner = container(knob)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(if enabled {
            Horizontal::Right
        } else {
            Horizontal::Left
        })
        .align_y(Alignment::Center);

    button(track_inner)
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(20.0))
        .padding(3)
        .style(move |_, status| theme::pill_switch_button_style(enabled, status))
        .on_press(on_toggle)
        .into()
}

/// Compact keycap hint chip (e.g. `Ctrl K`).
pub fn kbd_chip<'a, M: 'a>(label: &'a str) -> Element<'a, M> {
    container(
        text(label)
            .font(theme::FONT_MONO)
            .size(10)
            .color(theme::TEXT_MUTED),
    )
    .padding(Padding::from([2, 6]))
    .style(theme::kbd_chip_style)
    .into()
}

/// Dismissible inline status banner.
pub fn toast_banner<'a>(status: &'a StatusBanner) -> Element<'a, Message> {
    let (is_error, icon, accent, msg) = match status {
        StatusBanner::Info(m) => (false, Icon::CheckCircle, theme::ACCENT_EMERALD, m.as_str()),
        StatusBanner::Error(m) => (true, Icon::AlertCircle, theme::ACCENT_ROSE, m.as_str()),
    };

    let close_btn = button(icons::render(Icon::Close, 13.0, theme::TEXT_MUTED))
        .padding(Padding::from([4, 4]))
        .style(theme::icon_button_style)
        .on_press(Message::DismissStatus);

    container(
        row![
            icons::render(icon, 15.0, accent),
            text(msg)
                .font(theme::FONT_UI_MEDIUM)
                .size(12.5)
                .color(theme::TEXT_PRIMARY)
                .width(Length::Fill),
            close_btn,
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([9, 12]))
    .width(Length::Fill)
    .style(move |_| theme::toast_style(is_error))
    .into()
}
