//! Windows registry read helpers for Mylio.

pub const APP_KEY: &str = "Software\\Mylio\\Mylio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mylio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mylio") },
        RegValue { name: "Version",     value: String::from("v3.8.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mylio") },
        RegValue { name: "Publisher",       value: String::from("Mylio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mylio\\uninstall.exe\"") },
    ]
}
