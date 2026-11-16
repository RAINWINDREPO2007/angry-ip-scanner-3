//! Windows registry read helpers for Angry Ip Scanner 3.

pub const APP_KEY: &str = "Software\\Angry\\Angry Ip Scanner 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Angry Ip Scanner 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Angry Ip Scanner 3") },
        RegValue { name: "Version",     value: String::from("v2.5.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Angry Ip Scanner 3") },
        RegValue { name: "Publisher",       value: String::from("Angry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Angry Ip Scanner 3\\uninstall.exe\"") },
    ]
}
