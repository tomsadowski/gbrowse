// src/view/color.rs


use crate::primitives::Rect;
use crossterm::{
    style::{
        Color,
        ContentStyle,
        Attributes,
        Attribute,
        SetStyle,
    },
};


#[derive(Copy, Clone, Debug, Default)]
pub struct Style {
    pub underline: bool,
    pub bold: bool,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}
impl crossterm::Command for Style {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        let mut contentstyle = ContentStyle::new();
        contentstyle.foreground_color = self.fg;
        contentstyle.background_color = self.bg;
        let mut attributes = Attributes::none();
        if self.bold {
            attributes.set(Attribute::Bold);
        }
        if self.underline {
            attributes.set(Attribute::Underlined);
        }
        contentstyle.attributes = attributes;
        SetStyle(contentstyle).write_ansi(f)?;
        Ok(())
    }
}
