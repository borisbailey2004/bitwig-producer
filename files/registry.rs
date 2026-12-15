//! Windows registry read helpers for Bitwig Producer.

pub const APP_KEY: &str = "Software\\Bitwig\\Bitwig Producer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitwig Producer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitwig Producer") },
        RegValue { name: "Version",     value: String::from("v4.8.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitwig Producer") },
        RegValue { name: "Publisher",       value: String::from("Bitwig") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitwig Producer\\uninstall.exe\"") },
    ]
}
