//! Windows registry read helpers for Ansys Twin Builder 2024 R2.

pub const APP_KEY: &str = "Software\\Ansys\\Ansys Twin Builder 2024 R2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ansys Twin Builder 2024 R2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ansys Twin Builder 2024 R2") },
        RegValue { name: "Version",     value: String::from("v3.6.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ansys Twin Builder 2024 R2") },
        RegValue { name: "Publisher",       value: String::from("Ansys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ansys Twin Builder 2024 R2\\uninstall.exe\"") },
    ]
}
