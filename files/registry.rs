//! Windows registry read helpers for Chief Architect.

pub const APP_KEY: &str = "Software\\Chief\\Chief Architect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chief Architect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chief Architect") },
        RegValue { name: "Version",     value: String::from("v2.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chief Architect") },
        RegValue { name: "Publisher",       value: String::from("Chief") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chief Architect\\uninstall.exe\"") },
    ]
}
