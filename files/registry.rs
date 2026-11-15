//! Windows registry read helpers for Rufus.

pub const APP_KEY: &str = "Software\\Rufus\\Rufus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rufus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rufus") },
        RegValue { name: "Version",     value: String::from("v4.5.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rufus") },
        RegValue { name: "Publisher",       value: String::from("Rufus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rufus\\uninstall.exe\"") },
    ]
}
