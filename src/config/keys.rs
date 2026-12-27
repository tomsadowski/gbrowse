// src/config/keys.rs

use crate::{
    app::Action,
    config::{
        UserAssign,
        AssignResult,
        AssignErr,
        ValueResult,
        ValueErr,
    },
    view::{
        DialogType,
    },
};
use crossterm::event::KeyCode;


#[derive(Copy, Clone, Debug)]
pub struct KeyConfig {
    pub up:          KeyCode,
    pub down:        KeyCode,
    pub left:        KeyCode,
    pub right:       KeyCode,
    pub top:         KeyCode,
    pub bottom:      KeyCode,
    pub pgup:        KeyCode,
    pub pgdown:      KeyCode,
    pub cycle_left:  KeyCode,
    pub cycle_right: KeyCode,
    pub select:      KeyCode,
    pub unicode:     KeyCode,
    pub menu:        KeyCode,
    pub load_url:    KeyCode,
    pub save_url:    KeyCode,
    pub delete_tab:  KeyCode,
    pub new_tab:     KeyCode,
    pub yes:         KeyCode, 
    pub no:          KeyCode,
    pub cancel:      KeyCode,
} 
impl Default for KeyConfig {
    fn default() -> Self {
        Self {
            load_url:    KeyCode::Char('u'),
            menu:        KeyCode::Char('m'),
            save_url:    KeyCode::Char('U'),
            delete_tab:  KeyCode::Char('d'),
            new_tab:     KeyCode::Char('n'),
            up:          KeyCode::Up,
            down:        KeyCode::Down,
            left:        KeyCode::Left,
            right:       KeyCode::Right,
            top:         KeyCode::Home,
            bottom:      KeyCode::End,
            pgup:        KeyCode::PageUp,
            pgdown:      KeyCode::PageDown,
            cycle_left:  KeyCode::Char(','),
            cycle_right: KeyCode::Char('.'),
            select:      KeyCode::Enter,
            unicode:     KeyCode::Char('z'),
            yes:         KeyCode::Char('y'), 
            no:          KeyCode::Char('n'),
            cancel:      KeyCode::Esc,
        }
    }
}
impl UserAssign<()> for KeyConfig {
    type Field = Action;

    fn assign(&mut self, field: &Self::Field, value: toml::Value, _: &()) 
        -> AssignResult 
    {
        let get_keycode = || -> ValueResult<KeyCode> {
            if let toml::Value::String(s) = value {
                match s.as_str() {
                    "esc" | "escape" => Ok(KeyCode::Esc),
                    "ent" | "enter"  => Ok(KeyCode::Enter),
                    "space"          => Ok(KeyCode::Char(' ')),
                    "left"           => Ok(KeyCode::Left),
                    "up"             => Ok(KeyCode::Up),
                    "down"           => Ok(KeyCode::Down),
                    "right"          => Ok(KeyCode::Right),
                    "pgdown"         => Ok(KeyCode::PageDown),
                    "pgup"           => Ok(KeyCode::PageUp),
                    "end"            => Ok(KeyCode::End),
                    "home"           => Ok(KeyCode::Home),
                    s => s
                        .chars()
                        .next()
                        .map(KeyCode::Char)
                        .ok_or(ValueErr::InvalidParse(
                            "could not parse keycode from string".into()
                        )),
                }
            } else {
                Err(ValueErr::InvalidTomlType(value))
            }
        };
        let value = get_keycode().map_err(|e| AssignErr::ValueErr(format!("{field:?}"), e))?;
        match field {
            Action::LoadUrl    => self.load_url    = value,
            Action::SaveUrl    => self.save_url    = value,
            Action::Menu       => self.menu        = value,
            Action::MoveUp     => self.up          = value,
            Action::MoveDown   => self.down        = value,
            Action::MoveLeft   => self.left        = value,
            Action::MoveRight  => self.right       = value,
            Action::CycleLeft  => self.cycle_left  = value,
            Action::CycleRight => self.cycle_right = value,
            Action::DelTab     => self.delete_tab  = value,
            Action::NewTab     => self.new_tab     = value,
            Action::Select     => self.select      = value,
            Action::Unicode    => self.unicode     = value,
            Action::Yes        => self.yes         = value,
            Action::No         => self.no          = value,
            Action::Cancel     => self.cancel      = value,
            Action::Top        => self.top         = value,
            Action::Bottom     => self.bottom      = value,
            Action::PageUp     => self.pgup        = value,
            Action::PageDown   => self.pgdown      = value,
            _ => {},
        }
        Ok(())
    }
}
impl KeyConfig {
    pub fn get_tab_action(&self, kc: &KeyCode) -> Option<Action> {
        if        &self.load_url    == kc {Some(Action::LoadUrl)
        } else if &self.save_url    == kc {Some(Action::SaveUrl)
        } else if &self.cycle_left  == kc {Some(Action::CycleLeft)
        } else if &self.cycle_right == kc {Some(Action::CycleRight)
        } else if &self.delete_tab  == kc {Some(Action::DelTab)
        } else if &self.new_tab     == kc {Some(Action::NewTab)
        } else if &self.menu        == kc {Some(Action::Menu)
        } else                            {self.get_text_box_action(kc)}
    }

    pub fn get_text_box_action(&self, kc: &KeyCode) -> Option<Action> {
        if        &self.up          == kc {Some(Action::MoveUp)
        } else if &self.down        == kc {Some(Action::MoveDown)
        } else if &self.left        == kc {Some(Action::MoveLeft)
        } else if &self.right       == kc {Some(Action::MoveRight)
        } else if &self.select      == kc {Some(Action::Select)
        } else if &self.unicode     == kc {Some(Action::Unicode)
        } else if &self.top         == kc {Some(Action::Top)
        } else if &self.bottom      == kc {Some(Action::Bottom)
        } else if &self.pgup        == kc {Some(Action::PageUp)  
        } else if &self.pgdown      == kc {Some(Action::PageDown)
        } else {None}
    }

    pub fn get_edit_box_action(&self, kc: &KeyCode) -> Option<Action> {
        match kc {
            KeyCode::Left      => Some(Action::MoveLeft),
            KeyCode::Right     => Some(Action::MoveRight),
            KeyCode::Backspace => Some(Action::Backspace),
            KeyCode::Delete    => Some(Action::Delete),
            KeyCode::Enter     => Some(Action::Enter),
            KeyCode::Char(c)   => Some(Action::Insert(*c)),
            _                  => None,
        }
    }

    pub fn get_dlg_action(&self, dlg_type: &DialogType, kc: &KeyCode) -> Option<Action> {
        match dlg_type {
            DialogType::Ack    => self.get_ack_dlg_action(kc),
            DialogType::Ask    => self.get_ask_dlg_action(kc),
            DialogType::Edit   => self.get_edit_dlg_action(kc),
            DialogType::Select => self.get_select_dlg_action(kc),
            _ => None,
        }
    }

    pub fn get_ack_dlg_action(&self, _: &KeyCode) -> Option<Action> {
        Some(Action::Ack)
    }

    pub fn get_ask_dlg_action(&self, kc: &KeyCode) -> Option<Action> {
        if &self.cancel == kc { Some(Action::Cancel)
        } else if &self.yes == kc { Some(Action::Yes)
        } else if &self.no == kc { Some(Action::No)
        } else { None }
    }

    pub fn get_select_dlg_action(&self, kc: &KeyCode) -> Option<Action> {
        if &self.cancel == kc { Some(Action::Cancel)
        } else { self.get_text_box_action(kc) }
    }

    pub fn get_edit_dlg_action(&self, kc: &KeyCode) -> Option<Action> {
        if &self.cancel == kc { Some(Action::Cancel)
        } else { self.get_edit_box_action(kc) }
    }
}
