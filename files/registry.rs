//! Windows registry read helpers for Unity Muse.

pub const APP_KEY: &str = "Software\\Unity\\Unity Muse";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unity Muse";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unity Muse") },
        RegValue { name: "Version",     value: String::from("v3.1.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unity Muse") },
        RegValue { name: "Publisher",       value: String::from("Unity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unity Muse\\uninstall.exe\"") },
    ]
}
