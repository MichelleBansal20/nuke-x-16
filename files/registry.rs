//! Windows registry read helpers for Nuke X 16.

pub const APP_KEY: &str = "Software\\Nuke\\Nuke X 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nuke X 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nuke X 16") },
        RegValue { name: "Version",     value: String::from("v4.8.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nuke X 16") },
        RegValue { name: "Publisher",       value: String::from("Nuke") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nuke X 16\\uninstall.exe\"") },
    ]
}
