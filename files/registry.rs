//! Windows registry read helpers for Digikam.

pub const APP_KEY: &str = "Software\\Digikam\\Digikam";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Digikam";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Digikam") },
        RegValue { name: "Version",     value: String::from("v3.5.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Digikam") },
        RegValue { name: "Publisher",       value: String::from("Digikam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Digikam\\uninstall.exe\"") },
    ]
}
