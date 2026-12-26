//! Windows registry read helpers for Smartdriverupdater Pro.

pub const APP_KEY: &str = "Software\\Smartdriverupdater\\Smartdriverupdater Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smartdriverupdater Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smartdriverupdater Pro") },
        RegValue { name: "Version",     value: String::from("v1.8.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smartdriverupdater Pro") },
        RegValue { name: "Publisher",       value: String::from("Smartdriverupdater") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smartdriverupdater Pro\\uninstall.exe\"") },
    ]
}
