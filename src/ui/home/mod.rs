pub mod info;

use dioxus::prelude::*;

use crate::server::{Device, ID};

#[allow(non_snake_case, reason = "Returns Dioxus Element")]
pub fn Home() -> Element {
    let mut selectedDevice: Option<ID> = use_hook(|| None);

    let get_device = move |id: ID|  {
        // use signal for the device list to search for id.

        return Some(Device {id: id, name: "replace me".to_string(), nodes: Vec::new()})
    };

    let device_list: Vec<Device> = Vec::new();

    rsx!(
        
        div { 
            id: "homeContainer",
            class: "flex flex-1 bg-gray-300",

            // column of devices to select from
            div { 
                id: "deviceList",
                class: "w-50 min-h-full bg-gray-200",

                // create device column
                for device in device_list {
                    DeviceButton { 
                        name: device.name, 
                        id: device.id 
                    }
                }
            }

            // show info on selected device.
            div {
                id: "deviceInfo",
                class: "flex",

                if selectedDevice.is_some() {
                    info::DeviceInfo { device: get_device(selectedDevice.expect("smth"))}
                } else {
                    WelcomeMessage{}
                }
            }
        }
    )
}

#[component] 
fn WelcomeMessage() -> Element {
    rsx!(
        "No device selected yet."
    )
}

#[component]
fn DeviceButton(name: String, id: ID) -> Element {
    rsx!(
        div { 
            id: "device_{id:?}",
            key: "{id:?}",
            class: "",

            "{name}"
         }
    )
}