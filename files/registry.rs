//! Windows registry read helpers for Chemical Computing Group Moe.

pub const APP_KEY: &str = "Software\\Chemical\\Chemical Computing Group Moe";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chemical Computing Group Moe";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chemical Computing Group Moe") },
        RegValue { name: "Version",     value: String::from("v1.2.13") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chemical Computing Group Moe") },
        RegValue { name: "Publisher",       value: String::from("Chemical") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chemical Computing Group Moe\\uninstall.exe\"") },
    ]
}
