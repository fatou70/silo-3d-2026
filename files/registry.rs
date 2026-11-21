//! Windows registry read helpers for Silo 3D 2026.

pub const APP_KEY: &str = "Software\\Silo\\Silo 3D 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Silo 3D 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Silo 3D 2026") },
        RegValue { name: "Version",     value: String::from("v2.8.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Silo 3D 2026") },
        RegValue { name: "Publisher",       value: String::from("Silo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Silo 3D 2026\\uninstall.exe\"") },
    ]
}
