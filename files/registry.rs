//! Windows registry read helpers for Turbo Download Manager Chrome.

pub const APP_KEY: &str = "Software\\Turbo\\Turbo Download Manager Chrome";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Turbo Download Manager Chrome";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Turbo Download Manager Chrome") },
        RegValue { name: "Version",     value: String::from("v4.4.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Turbo Download Manager Chrome") },
        RegValue { name: "Publisher",       value: String::from("Turbo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Turbo Download Manager Chrome\\uninstall.exe\"") },
    ]
}
