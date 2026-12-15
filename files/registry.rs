//! Windows registry read helpers for Xln Audio Life.

pub const APP_KEY: &str = "Software\\Xln\\Xln Audio Life";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xln Audio Life";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xln Audio Life") },
        RegValue { name: "Version",     value: String::from("v2.7.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xln Audio Life") },
        RegValue { name: "Publisher",       value: String::from("Xln") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xln Audio Life\\uninstall.exe\"") },
    ]
}
