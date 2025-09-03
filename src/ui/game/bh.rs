use dioxus::prelude::*;

use crate::server::BhapticsContext;

pub fn DisplayBH(ctx: BhapticsContext) -> Element {
    rsx!{
        "bhaptics game"
    }
} 