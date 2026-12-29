//! Icons of Lucide that GPUI Component does not bring.

use dsp::Kind;
use gpui_kit::component::{Icon, IconName};

macro_rules! lucide {
    ($name:literal) => {
        Icon::empty().data(include_bytes!(concat!("../assets/", $name, ".svg")))
    };
}

pub fn microphone(is_muted: bool) -> Icon {
    if is_muted {
        Icon::empty().data(include_bytes!("../assets/mic-off.svg"))
    } else {
        Icon::new(IconName::Mic)
    }
}

pub fn headphones() -> Icon {
    Icon::empty().data(include_bytes!("../assets/headphones.svg"))
}

pub fn trash() -> Icon {
    Icon::empty().data(include_bytes!("../assets/trash.svg"))
}

pub fn sliders() -> Icon {
    Icon::empty().data(include_bytes!("../assets/sliders-horizontal.svg"))
}

pub fn info() -> Icon {
    lucide!("info")
}

pub fn gauge() -> Icon {
    lucide!("gauge")
}

pub fn enlarge() -> Icon {
    lucide!("maximize-2")
}

pub fn close() -> Icon {
    lucide!("x")
}

pub fn filter(kind: Kind) -> Icon {
    match kind {
        Kind::Noise => lucide!("audio-lines"),
        Kind::Equalizer => lucide!("sliders-vertical"),
        Kind::Compressor => lucide!("fold-vertical"),
        Kind::Expander => lucide!("unfold-vertical"),
        Kind::Limiter => lucide!("shield-check"),
    }
}

/// By the name of a preset of the program. Those of the user have a person.
pub fn preset(name: &str) -> Icon {
    match name {
        "Comme OBS" => lucide!("video"),
        "Comme OBS v2" => lucide!("feather"),
        "Naturel" => lucide!("leaf"),
        "Appel" => lucide!("phone"),
        "Streaming" => lucide!("radio"),
        "Podcast" => microphone(false),
        "Pièce bruyante" => lucide!("fan"),
        "Sans traitement" => lucide!("circle-off"),
        _ => lucide!("user-round"),
    }
}
