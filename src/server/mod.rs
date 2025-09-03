
#[derive(Clone, Debug, PartialEq)]
pub struct ID(pub String);

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: ID,
    pub name: String,
    pub nodes: Vec<(f32, f32, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GameType {
    None,
    VRChat(VrcContext),
    Bhaptic(BhapticsContext),
    Custom(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct VrcContext {
    pub parameters: Vec<String>,
    pub avatar_id: Option<String>,
    pub prefab_params: u32,
    pub prefab_num: u32,
    pub recieve_port: u16,
    pub send_port: u16,
    pub using_oscquery: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BhapticsContext {
    pub game_name: String,
    pub api_version: u32,

}