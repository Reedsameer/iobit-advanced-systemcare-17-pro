//! Windows registry read helpers for Iobit Advanced Systemcare 17 Pro.

pub const APP_KEY: &str = "Software\\Iobit\\Iobit Advanced Systemcare 17 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Iobit Advanced Systemcare 17 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Iobit Advanced Systemcare 17 Pro") },
        RegValue { name: "Version",     value: String::from("v1.2.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Iobit Advanced Systemcare 17 Pro") },
        RegValue { name: "Publisher",       value: String::from("Iobit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Iobit Advanced Systemcare 17 Pro\\uninstall.exe\"") },
    ]
}
