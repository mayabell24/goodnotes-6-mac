//! Windows registry read helpers for Goodnotes 6 Mac.

pub const APP_KEY: &str = "Software\\Goodnotes\\Goodnotes 6 Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodnotes 6 Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodnotes 6 Mac") },
        RegValue { name: "Version",     value: String::from("v4.9.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodnotes 6 Mac") },
        RegValue { name: "Publisher",       value: String::from("Goodnotes") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodnotes 6 Mac\\uninstall.exe\"") },
    ]
}
