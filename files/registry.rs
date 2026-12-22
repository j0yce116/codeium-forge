//! Windows registry read helpers for Codeium Forge.

pub const APP_KEY: &str = "Software\\Codeium\\Codeium Forge";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Codeium Forge";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Codeium Forge") },
        RegValue { name: "Version",     value: String::from("v1.4.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Codeium Forge") },
        RegValue { name: "Publisher",       value: String::from("Codeium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Codeium Forge\\uninstall.exe\"") },
    ]
}
