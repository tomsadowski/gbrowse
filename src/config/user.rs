// src/config/user.rs

use crate::{
    primitives::util,
    config::{
        KeyConfig, 
        StyleConfig,
        UserAssign, 
        UserTable, 
        AssignResult, 
        AssignErr, 
        ValueResult, 
        ValueErr,
    }
};


pub const DATA_PATH: &str = "gdata";
pub const SAVE_FILE: &str = "gdata/urls";
pub const INIT_FILE: &str = "gdata/init";
pub const STYLES_PATH: &str = "gdata/styles";
pub const KEYS_PATH: &str = "gdata/keys";

pub fn get_init_file(f: &str) -> String {
    format!("{DATA_PATH}/{f}")
}

pub fn get_keys_file_path(f: &str) -> String {
    format!("{KEYS_PATH}/{f}")
}

pub fn get_styles_file_path(f: &str) -> String {
    format!("{STYLES_PATH}/{f}")
}


#[derive(Debug)]
pub enum UserConfigField {
    InitUrl, 
    SaveFile,
    Timeout, 
    Style, 
    Keys,
}
impl std::str::FromStr for UserConfigField {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "init_url"  => Ok(Self::InitUrl),
            "timeout"   => Ok(Self::Timeout),
            "style"     => Ok(Self::Style),
            "keys"      => Ok(Self::Keys),
            "gsave" | 
            "save_file" => Ok(Self::SaveFile),
            s => Err(format!("No field {s} in User table")),
        }
    }
}
impl std::fmt::Display for UserConfigField {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::InitUrl  => write!(f, "init_url"),
            Self::Timeout  => write!(f, "timeout"),
            Self::Style    => write!(f, "style"),
            Self::Keys     => write!(f, "keys"),
            Self::SaveFile => write!(f, "save_file"),
        }
    }
}

#[derive(Debug)]
pub struct UserConfig {
    pub timeout: u64,
    pub save_file: String,
    pub init_url: String,
    pub style: StyleConfig,
    pub keys: KeyConfig,
    pub urls: Vec<String>,
} 
impl Default for UserConfig {
    fn default() -> Self {
        let urls: Vec<String> = match std::fs::read_to_string(&SAVE_FILE) {
            Ok(s)  => s.lines().map(|s| String::from(s)).collect(),
            Err(_) => vec![],
        };
        Self {
            timeout:        10,
            init_url:       "gemini://geminiprotocol.net/".into(),
            save_file:      SAVE_FILE.into(),
            style:          StyleConfig::default(),
            keys:           KeyConfig::default(),
            urls,
        }
    }
}
impl UserAssign<()> for UserConfig {
    type Field = UserConfigField;
    fn assign(&mut self, field: &Self::Field, value: toml::Value, _: &()) 
        -> AssignResult 
    {
        use toml::Value;
        match (field, value) {
            (UserConfigField::InitUrl, Value::String(value)) => {
                self.init_url = value.into();
            }
            (UserConfigField::SaveFile, Value::String(value)) => {
                self.save_file = format!("{}/{value}", DATA_PATH);
            }
            (UserConfigField::Timeout, Value::Integer(value)) => {
                self.timeout = u64::try_from(value)
                    .map_err(|e| 
                        AssignErr::value_err(
                            field, ValueErr::InvalidParse(e.to_string())
                    ))?;
            }
            // read style from another file
            (UserConfigField::Style, Value::String(filename)) => {
                return self.set_style_file(&filename)
            }
            // read style from this file
            (UserConfigField::Style, Value::Table(table)) => {
                return self.set_style_table(table)
            }
            // read keys from another file
            (UserConfigField::Keys, Value::String(filename)) => {
                return self.set_keys_file(&filename)
            }
            // read keys from this file
            (UserConfigField::Keys, Value::Table(table)) => {
                return self.set_keys_table(table)
            }
            (field, value) => return Err(AssignErr::value_err(
                field, ValueErr::InvalidTomlType(value)
            ))
        }
        Ok(())
    }
}
impl UserConfig {
    pub fn set_style_file(&mut self, filename: &str) -> AssignResult {
        let string = &std::fs::read_to_string(get_styles_file_path(&filename))
            .map_err(|e| AssignErr::value_err(
                UserConfigField::Style, ValueErr::Message(e.to_string())
            ))?;
        let (style, style_result) = StyleConfig::from_str(string, &());
        self.style = style;
        return style_result.map_err(
            |e| AssignErr::value_err(UserConfigField::Style, ValueErr::TableErr(e))
        )
    }

    pub fn set_style_table(&mut self, table: toml::Table) -> AssignResult {
        let (style, style_result) = StyleConfig::from_table(table, &());
        self.style = style;
        return style_result.map_err(
            |e| AssignErr::value_err(UserConfigField::Style, ValueErr::TableErr(e))
        )
    }

    pub fn set_keys_file(&mut self, filename: &str) -> AssignResult {
        let string = &std::fs::read_to_string(get_keys_file_path(&filename))
            .map_err(|e| AssignErr::value_err(
                UserConfigField::Keys, ValueErr::Message(e.to_string())
            ))?;
        let (keys, keys_result) = KeyConfig::from_str(string, &());
        self.keys = keys;
        return keys_result.map_err(
            |e| AssignErr::value_err(UserConfigField::Keys, ValueErr::TableErr(e))
        )
    }

    pub fn set_keys_table(&mut self, table: toml::Table) -> AssignResult {
        let (keys, style_result) = KeyConfig::from_table(table, &());
        self.keys = keys;
        return style_result.map_err(
            |e| AssignErr::value_err(UserConfigField::Keys, ValueErr::TableErr(e))
        )
    }

    // may fail when saving a URL or writing to the URL file
    pub fn save_url(&mut self, url: &url::Url) -> Result<(), String> {
        let url_str = url.to_string();
        if self.urls.iter().any(|url| **url == url_str) {
            Err(format!("URL {url_str} already saved"))
        } else {
            self.urls.push(url_str.clone());
            match std::fs::OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.save_file) 
            {
                Err(e) => Err(format!("could not create save file: {e}")),
                Ok(mut f) => {
                    use std::io::Write;
                    for url in self.urls.iter() {
                        let _ = f.write(&format!("{url}\n").as_bytes());
                    }
                    Ok(())
                }
            }
        }
    }
}
