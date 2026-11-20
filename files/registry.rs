//! Windows registry read helpers for Liquid Studio 2026.

pub const APP_KEY: &str = "Software\\Liquid\\Liquid Studio 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Liquid Studio 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Liquid Studio 2026") },
        RegValue { name: "Version",     value: String::from("v3.3.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Liquid Studio 2026") },
        RegValue { name: "Publisher",       value: String::from("Liquid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Liquid Studio 2026\\uninstall.exe\"") },
    ]
}
