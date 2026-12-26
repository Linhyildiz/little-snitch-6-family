//! Windows registry read helpers for Little Snitch 6 Family.

pub const APP_KEY: &str = "Software\\Little\\Little Snitch 6 Family";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Little Snitch 6 Family";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Little Snitch 6 Family") },
        RegValue { name: "Version",     value: String::from("v2.7.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Little Snitch 6 Family") },
        RegValue { name: "Publisher",       value: String::from("Little") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Little Snitch 6 Family\\uninstall.exe\"") },
    ]
}
