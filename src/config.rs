// src/config.rs

mod keys;
mod style;
mod user;

pub use keys::KeyConfig;
pub use user::{
    UserConfig, 
    UserConfigField,
    DATA_PATH,
    SAVE_FILE,
    INIT_FILE,
    STYLES_PATH,
    KEYS_PATH,
    get_init_file,
    get_keys_file_path,
    get_styles_file_path,
};
pub use style::{
    StyleConfig, 
    BorderField, 
    BorderParamsField, 
    StyleField, 
    TextStyleParamsField
};


#[derive(Debug)]
pub enum ValueErr {
    InvalidTomlType(toml::Value),
    InvalidParse(String),
    Message(String),
    TableErr(Vec<AssignErr>)
}
impl std::fmt::Display for ValueErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for e in self.inner_display().iter() {
            let _ = write!(f, "\n{e}");
        }
        Ok(())
    }
}
impl ValueErr {
    pub fn inner_display(&self) -> Vec<String> {
        match self {
            Self::InvalidTomlType(t) => vec![format!("'{t} is not a valid TOML type'")],
            Self::InvalidParse(s) => vec![format!("'Failed to parse value. {s}'")],
            Self::Message(msg) => vec![format!("'{msg}'")],
            Self::TableErr(v) => v.iter().flat_map(|v| v.inner_display()).collect(),
        }
    }
}

#[derive(Debug)]
pub enum AssignErr {
    KeyErr(String),
    ValueErr(String, ValueErr),
    InnerErr(ValueErr),
}
impl AssignErr {
    pub fn value_err<F: std::fmt::Display>(field: F, value: ValueErr) -> Self {
        Self::ValueErr(field.to_string(), value)
    }
    pub fn inner_display(&self) -> Vec<String> {
        match self {
            Self::KeyErr(s) => vec![format!("{s}")],
            Self::InnerErr(v) => v.inner_display(),
            Self::ValueErr(s, v) => 
                v.inner_display().iter()
                    .map(|v| format!("{s} > {v}")).collect(),
            
        }
    }
}
impl std::fmt::Display for AssignErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for e in self.inner_display().iter() {
            let _ = write!(f, "\n{e}");
        }
        Ok(())
    }
}

pub type ValueResult<T> = std::result::Result<T, ValueErr>;
pub type AssignResult = std::result::Result<(), AssignErr>;

pub trait UserAssign<C> {
    type Field;
    // C is context provided by caller
    fn assign(&mut self, _: &Self::Field, _: toml::Value, _: &C) -> AssignResult;
    // default to empty implementation
    fn load_context(&mut self, _: &mut toml::Table) {}
}

pub trait UserTable<C>: Sized {
    // always return an instance, collecting all errors encountered
    // into one large error
    fn from_table(_: toml::Table, _: &C) -> (Self, Result<(), Vec<AssignErr>>);
    // same idea as `from_table`
    fn from_str(_: &str, _: &C) -> (Self, Result<(), Vec<AssignErr>>);
    // update all valid assignments, return an error if any assignment
    // returned an error
    fn update_from_table(&mut self, _: toml::Table, _: &C) -> Result<(), Vec<AssignErr>>;
}

impl<T, F, C> UserTable<C> for T
where   T: UserAssign<C, Field = F> + Default,
        F: std::str::FromStr<Err = String>
{
    fn from_table(mut table: toml::Table, context: &C) -> (Self, Result<(), Vec<AssignErr>>) {
        let mut user_table = Self::default();
        user_table.load_context(&mut table);
        let mut errors = vec![];
        for (key, value) in table.into_iter() {
            match F::from_str(&key) {
                Err(e)    => errors.push(AssignErr::KeyErr(e)),
                Ok(field) => match user_table.assign(&field, value, context) {
                    Err(e) => errors.push(e),
                    _ => {}
                }
            }
        }
        if errors.len() > 0 {
            (user_table, Err(errors))
        } else {
            (user_table, Ok(()))
        }
    }

    fn from_str(s: &str, ctx: &C) -> (Self, Result<(), Vec<AssignErr>>) {  
        let mut user_table = Self::default();
        let mut errors = vec![];
        match s.parse::<toml::Table>() {
            Err(e) => errors.push(AssignErr::KeyErr(e.to_string())),
            Ok(mut table) => {
                user_table.load_context(&mut table);
                match user_table.update_from_table(table, ctx) {
                    Err(e) => errors.push(AssignErr::InnerErr(ValueErr::TableErr(e))),
                    _ => {}
                }
            }
        }
        if errors.len() > 0 {
            (user_table, Err(errors))
        } else {
            (user_table, Ok(()))
        }
    }

    fn update_from_table(&mut self, mut table: toml::Table, context: &C) 
        -> Result<(), Vec<AssignErr>> 
    {
        self.load_context(&mut table);
        let mut errors = vec![];
        for (key, value) in table.into_iter() {
            match F::from_str(&key) {
                Err(e)    => errors.push(AssignErr::KeyErr(e)),
                Ok(field) => match self.assign(&field, value, context) {
                    Err(e) => errors.push(e),
                    _ => {}
                }
            }
        }
        if errors.len() > 0 { Err(errors) } else { Ok(()) }
    }
}
