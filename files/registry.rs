//! Windows registry read helpers for Logseq Pro Desktop.

pub const APP_KEY: &str = "Software\\Logseq\\Logseq Pro Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Logseq Pro Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Logseq Pro Desktop") },
        RegValue { name: "Version",     value: String::from("v3.8.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Logseq Pro Desktop") },
        RegValue { name: "Publisher",       value: String::from("Logseq") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Logseq Pro Desktop\\uninstall.exe\"") },
    ]
}
