//! Windows registry read helpers for Sql Sentry 19.

pub const APP_KEY: &str = "Software\\Sql\\Sql Sentry 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sql Sentry 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sql Sentry 19") },
        RegValue { name: "Version",     value: String::from("v4.9.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sql Sentry 19") },
        RegValue { name: "Publisher",       value: String::from("Sql") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sql Sentry 19\\uninstall.exe\"") },
    ]
}
