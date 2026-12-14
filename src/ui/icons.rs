// UI icons derived from Lucide (ISC License; portions from Feather Icons, MIT).
// See THIRD_PARTY_NOTICES.md for full license text.

use std::sync::LazyLock;

use iced::widget::svg;
use iced::{Color, Element, Length};

use crate::model::McpTransport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sparkles,
    Server,
    Puzzle,
    Search,
    Refresh,
    Close,
    FolderOpen,
    Copy,
    CheckCircle,
    AlertCircle,
    Terminal,
    Globe,
    ChevronRight,
}

static SPARKLES: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/sparkles.svg")));
static SERVER: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/server.svg")));
static PUZZLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/puzzle.svg")));
static SEARCH: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/search.svg")));
static REFRESH: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/refresh.svg")));
static CLOSE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/close.svg")));
static FOLDER_OPEN: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/folder-open.svg"))
});
static COPY: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/copy.svg")));
static CHECK_CIRCLE: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/check-circle.svg"))
});
static ALERT_CIRCLE: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/alert-circle.svg"))
});
static TERMINAL: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/terminal.svg")));
static GLOBE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/icons/globe.svg")));
static CHEVRON_RIGHT: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/chevron-right.svg"))
});

impl Icon {
    pub fn for_transport(transport: &McpTransport) -> Self {
        match transport {
            McpTransport::Stdio { .. } => Icon::Terminal,
            McpTransport::Http { .. } => Icon::Globe,
            McpTransport::Unknown => Icon::Server,
        }
    }

    fn handle(self) -> svg::Handle {
        match self {
            Icon::Sparkles => SPARKLES.clone(),
            Icon::Server => SERVER.clone(),
            Icon::Puzzle => PUZZLE.clone(),
            Icon::Search => SEARCH.clone(),
            Icon::Refresh => REFRESH.clone(),
            Icon::Close => CLOSE.clone(),
            Icon::FolderOpen => FOLDER_OPEN.clone(),
            Icon::Copy => COPY.clone(),
            Icon::CheckCircle => CHECK_CIRCLE.clone(),
            Icon::AlertCircle => ALERT_CIRCLE.clone(),
            Icon::Terminal => TERMINAL.clone(),
            Icon::Globe => GLOBE.clone(),
            Icon::ChevronRight => CHEVRON_RIGHT.clone(),
        }
    }
}

pub fn render<'a, M: 'a>(icon: Icon, size: f32, color: Color) -> Element<'a, M> {
    svg(icon.handle())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}
