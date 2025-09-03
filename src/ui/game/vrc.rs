use dioxus::prelude::*;

use crate::server::VrcContext;

pub fn DisplayVRC(ctx: VrcContext) -> Element {
    rsx!{
        "{ctx:?}"
    }
} 