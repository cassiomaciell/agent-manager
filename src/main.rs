#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod model;
mod platform;
mod provider;
mod ui;

use iced::{Size, window};

use crate::app::AgentManager;

const WINDOW_ICON_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba"));
const WINDOW_ICON_SIZE: u32 = 128;

fn load_window_icon() -> Option<window::Icon> {
    window::icon::from_rgba(WINDOW_ICON_RGBA.to_vec(), WINDOW_ICON_SIZE, WINDOW_ICON_SIZE).ok()
}

fn main() -> iced::Result {
    let icon = load_window_icon();

    iced::application(AgentManager::boot, AgentManager::update, AgentManager::view)
        .title(AgentManager::title)
        .theme(AgentManager::theme)
        .subscription(AgentManager::subscription)
        .font(ui::theme::INTER_REGULAR_BYTES)
        .font(ui::theme::INTER_MEDIUM_BYTES)
        .font(ui::theme::INTER_SEMIBOLD_BYTES)
        .font(ui::theme::JETBRAINS_MONO_BYTES)
        .default_font(ui::theme::FONT_UI)
        .window(window::Settings {
            size: Size::new(1060.0, 680.0),
            min_size: Some(Size::new(800.0, 520.0)),
            position: window::Position::Centered,
            visible: false,
            resizable: true,
            icon,
            ..Default::default()
        })
        .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_prerendered_window_icon() {
        assert!(load_window_icon().is_some());
    }
}
