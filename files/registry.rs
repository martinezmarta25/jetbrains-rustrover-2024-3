//! Windows registry read helpers for Jetbrains Rustrover 2024 3.

pub const APP_KEY: &str = "Software\\Jetbrains\\Jetbrains Rustrover 2024 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jetbrains Rustrover 2024 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jetbrains Rustrover 2024 3") },
        RegValue { name: "Version",     value: String::from("v3.6.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jetbrains Rustrover 2024 3") },
        RegValue { name: "Publisher",       value: String::from("Jetbrains") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jetbrains Rustrover 2024 3\\uninstall.exe\"") },
    ]
}
