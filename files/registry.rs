//! Windows registry read helpers for Audio Imperia Chorus.

pub const APP_KEY: &str = "Software\\Audio\\Audio Imperia Chorus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audio Imperia Chorus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audio Imperia Chorus") },
        RegValue { name: "Version",     value: String::from("v2.2.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audio Imperia Chorus") },
        RegValue { name: "Publisher",       value: String::from("Audio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audio Imperia Chorus\\uninstall.exe\"") },
    ]
}
