//! Windows registry read helpers for Embarcadero Rad Studio 11.

pub const APP_KEY: &str = "Software\\Embarcadero\\Embarcadero Rad Studio 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Embarcadero Rad Studio 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Embarcadero Rad Studio 11") },
        RegValue { name: "Version",     value: String::from("v4.5.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Embarcadero Rad Studio 11") },
        RegValue { name: "Publisher",       value: String::from("Embarcadero") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Embarcadero Rad Studio 11\\uninstall.exe\"") },
    ]
}
