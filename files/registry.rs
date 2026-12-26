//! Windows registry read helpers for Mysql Workbench Se 9.

pub const APP_KEY: &str = "Software\\Mysql\\Mysql Workbench Se 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mysql Workbench Se 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mysql Workbench Se 9") },
        RegValue { name: "Version",     value: String::from("v4.4.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mysql Workbench Se 9") },
        RegValue { name: "Publisher",       value: String::from("Mysql") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mysql Workbench Se 9\\uninstall.exe\"") },
    ]
}
