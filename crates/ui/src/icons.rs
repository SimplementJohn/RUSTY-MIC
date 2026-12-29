//! Icons of Lucide that GPUI Component does not bring.

use gpui_kit::component::{Icon, IconName};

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
