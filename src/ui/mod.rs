pub mod home;
pub mod nodes;
pub mod game;

use home::Home;
use nodes::Nodes;
use game::Game;


use dioxus::prelude::*;


#[derive(Routable, Clone, PartialEq)]
pub enum Router {
    #[layout(NavBar)]
    #[route("/")]
    Home,
    #[route("/nodes")]
    Nodes,
    #[route("/game")]
    Game,
}

#[allow(non_snake_case, reason = "Returns Dioxus Element")]
/// Main Navbar that should always be visible
fn NavBar() -> Element {
    rsx!(
        div {
            id: "AppRoot",
            class: "h-screen w-screen flex flex-col",

            div {
                id: "navbar",
                class: "bg-gray-600 p-3 flex-shrink-0 space-x-4",

                NavLink {
                    to: Router::Home,
                    name: "Devices",
                }

                NavLink {
                    to: Router::Nodes,
                    name: "Nodes"
                }
                
                NavLink {
                    to: Router::Game,
                    name: "Game"
                }
            }
            Outlet::<Router> {}            
        }
    )
}

#[component]
#[allow(non_snake_case, reason = "Returns Dioxus Element")]
/// Buttons at top of nav bar
fn NavLink(to: Router, name: String) -> Element {
    rsx!(
        Link {
            to: to,
            span {
                class: "rounded-sm bg-gray-400 px-2 py-1 hover:bg-gray-500",
                "{name}" 
            }   
        }
    )
}