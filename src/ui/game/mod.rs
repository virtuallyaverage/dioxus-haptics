mod vrc;
mod bh;

use dioxus::prelude::*;

use crate::server::GameType;


#[allow(non_snake_case, reason = "Returns Dioxus Element")]
pub fn Game() -> Element {
    // source game from context
    let game = use_context::<GameType>();

    match game {
        GameType::None => {
            rsx!(
                div { 
                    "No games are connected."
                }
            );
        },
        GameType::VRChat(vrc) => {
            vrc::DisplayVRC(vrc);
        },
        GameType::Bhaptic(bh) => {
            bh::DisplayBH(bh);
        },
        GameType::Custom(name) => {
            rsx!("Custom game with name: {name}");
        }
    }
    rsx!(
        "Game view"
    )
}