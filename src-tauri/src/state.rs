use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Pass,
    Fail,
    Skip,
    Reset,
}

pub struct AppState {
    pub active_game_id: Mutex<Option<i64>>,
    pub current_code_id: Mutex<Option<i64>>, // To know what we are Passing/Failing
    pub current_policy: Mutex<String>,
    pub hotkey_map: Mutex<HashMap<String, Action>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            active_game_id: Mutex::new(None),
            current_code_id: Mutex::new(None),
            current_policy: Mutex::new("UPPER_ONLY".to_string()),
            hotkey_map: Mutex::new(HashMap::from([
                ("Ctrl+Shift+Up".to_string(), Action::Pass),
                ("Ctrl+Shift+Down".to_string(), Action::Fail),
                ("Ctrl+Shift+Right".to_string(), Action::Skip),
                ("Ctrl+Shift+Left".to_string(), Action::Reset),
            ])),
        }
    }
}
