// src/view/page.rs

use crate::{
    primitives::{
        Rect, 
        Pos, 
        Dim, 
        PointMatrix, 
        util,
    },
    view::{
        Style, 
        View, 
    },
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{
    UnicodeWidthStr,
    UnicodeWidthChar,
};
use unicode_properties::{
    UnicodeGeneralCategory, 
    UnicodeEmoji, 
    GeneralCategory, 
    EmojiStatus,
};
use crossterm::{
    QueueableCommand, 
    cursor, 
    style,
};
use std::{
    collections::HashMap,
    fmt::Debug,
};


#[derive(Copy, Clone, Debug)]
pub struct TextParams {
    pub style: Style,
    pub wrap:  bool,
}
impl From<&TextParams> for Style {
    fn from(text_params: &TextParams) -> Self { text_params.style }
}
impl Default for TextParams {
    fn default() -> Self { Self { style: Style::default(), wrap: true } }
}
impl TextParams {
    // split at spaces within width and split at lines
    pub fn get_matrix(&self, string: &str, width: usize) -> Vec<Vec<String>> {
        if string.len() == 0 {
            vec![vec![]]
        } else if self.wrap {
            string
                .lines()
                .flat_map(|line| util::get_wrapped_text(line, width))
                .collect()
        } else {
            string
                .lines()
                .map(|line| UnicodeSegmentation::graphemes(line, true)
                    .map(|s| s.to_string()).collect()
                )
                .collect()
        }
    }
}

pub fn get_indexed_matrix(
    edit: bool,
    width: usize, 
    styles: &[TextParams], 
    source: &[impl std::fmt::Display],
) -> (Vec<usize>, PointMatrix<String>) {
    let (indexes, matrix): (Vec<usize>, Vec<Vec<String>>) = styles
        .iter()
        .zip(source.iter())
        .enumerate()
        .flat_map(|(idx, (style, source))| 
            style
                .get_matrix(&source.to_string(), width)
                .into_iter()
                .map(move |text| (idx, text))
        ).unzip();
    let matrix = if edit {
        PointMatrix::from(matrix).editor()
    } else {
        PointMatrix::from(matrix)
    };
    (indexes, matrix)
}

#[derive(Copy, Clone, Debug, Default)]
pub struct CursorView {
    pub head:   usize,  // data head
    pub scroll: usize,  // start of displayable data
    pub cursor: u16,    // on-screen cursor
    pub size:   u16,    // width or height of rectangle
}
impl CursorView {
    pub fn from_size(size: u16) -> Self {
        Self { scroll: 0, head: 0, cursor: 0, size }
    }
    pub fn get_unit_view<T>(self, vec: &Vec<T>) -> Vec<&T> {
        vec
            .iter()
            .skip(self.scroll)
            .take(self.size.into())
            .collect() 
    }
    pub fn get_weighted_view(self, vec: &[String]) -> Vec<(u16, &str)> {
        let size = self.size;  
        let mut text = vec.iter().skip(self.scroll);
        let mut acc_size: u16 = 0;
        let mut result = vec![];
        while let Some(c) = text.next() && acc_size < size {
            let width = u16::try_from(c.width()).ok().unwrap_or(0);
            acc_size += width;
            result.push((width, c.as_str()));
        }
        result
    }
    // assure cursor position fits in the new bounds
    pub fn resize(&mut self, new_head: usize, new_size: u16) {
        if new_size == self.size {
            self.update(new_head);
        } else if new_size < self.size {
            self.size = new_size;
            self.head = new_head;
            // no scroll, cursor will be head as u16
            if self.head <= self.size as usize {
                self.scroll = 0;
                self.cursor = self.head as u16;
            // position must be lowered to fit within new bounds
            } else if self.cursor > self.size.saturating_sub(1) {
                self.scroll = self.head - (self.size.saturating_sub(1) as usize);
                self.cursor = self.size.saturating_sub(1);
            // cursor need not change
            } else {
                self.scroll = self.head.saturating_sub(self.cursor.into());
            }
        } else {
            // no scroll, cursor will be head as u16
            if new_head <= new_size as usize {
                self.scroll = 0;
                self.cursor = new_head as u16;
                self.size = new_size;
                self.head = new_head;
            // ensure the distance between cursor and size does not increase
            } else {
                let delta = self.size - self.cursor;
                self.cursor = new_size - delta;
                self.scroll = new_head.saturating_sub(self.cursor.into());
                self.size = new_size;
                self.head = new_head;
            }
        }
    }
    pub fn update(&mut self, new_head: usize) -> bool {
        // no move
        if self.head == new_head {
            false
        // move forward
        } else if self.head < new_head {
            let delta = new_head - self.head;
            let max_delta = self.size
                .saturating_sub(1)
                .saturating_sub(self.cursor);
            // no scroll
            if delta < max_delta as usize { 
                self.cursor += delta as u16;
                self.head = new_head;
                false
            // scroll forward
            } else {
                self.scroll += delta - max_delta as usize;
                self.cursor += max_delta;
                self.head = new_head;
                true
            }
        // move backward
        } else { 
            let delta = self.head - new_head;
            // no scroll
            if delta <= self.cursor as usize {
                self.cursor -= delta as u16;
                self.head = new_head;
                false
            // scroll backward
            } else { 
                self.scroll = self.scroll.saturating_sub(
                    delta - self.cursor as usize
                );
                self.cursor = (new_head - self.scroll) as u16;
                self.head = new_head;
                true
            }
        } 
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct PointView {
    pos: Pos,
    x: CursorView,
    y: CursorView,
}
impl From<&PointView> for Rect {
    fn from(point_view: &PointView) -> Self {
        Rect::from(point_view.dim()).with_pos(point_view.pos()) 
    }
}
impl From<&Rect> for PointView {
    fn from(rect: &Rect) -> Self {
        Self {
            x: CursorView::from_size(rect.w()),
            y: CursorView::from_size(rect.h()),
            pos: rect.pos(),
        }
    }
}
impl PointView {
    pub fn get_x_view(&self) -> CursorView {self.x}
    pub fn get_y_view(&self) -> CursorView {self.y}
    pub fn dim(&self) -> Dim {Dim(self.x.size, self.y.size)}  
    pub fn pos(&self) -> Pos {self.pos}
    pub fn get_x_cursor(&self) -> u16 {self.pos.x() + self.x.cursor}
    pub fn get_y_cursor(&self) -> u16 {self.pos.y() + self.y.cursor}
    pub fn get_width(&self) -> u16 {self.x.size}
    pub fn get_height(&self) -> u16 {self.y.size}
    pub fn get_x_scroll(&self) -> usize {self.x.scroll}
    pub fn get_y_scroll(&self) -> usize {self.y.scroll}
    pub fn resize(&mut self, matrix: &PointMatrix<String>, rect: &Rect) {
        self.pos = rect.pos();
        self.y.resize(matrix.point.y.head, rect.h());
        self.x.resize(matrix.get_weighted_x(), rect.w());
    }
    pub fn update(&mut self, matrix: &PointMatrix<String>) -> bool {
        let y = self.y.update(matrix.point.y.head);
        let x = self.x.update(matrix.get_weighted_x());
        x || y
    }
    pub fn draw(&self, w: &mut impl std::io::Write) -> std::io::Result<()> {
        w
            .queue(cursor::MoveTo(self.get_x_cursor(), self.get_y_cursor()))?
            .queue(cursor::Show)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct PageParams<T: std::fmt::Display> {
    pub max: Option<u16>,
    pub edit: bool,
    pub style: Style,
    pub styles: Vec<TextParams>,
    pub source: Vec<T>,
}

impl<T: std::fmt::Display> Default for PageParams<T> {
    fn default() -> Self {
        Self {
            max: None,
            edit: false,
            style: Style::default(),
            styles: vec![],
            source: vec![],
        }
    }
}
impl<T: std::fmt::Display> PageParams<T> {
    pub fn new() -> Self {
        Self::default() 
    }
    pub fn edit(mut self, b: bool) -> Self {
        self.edit = b; self 
    }
    pub fn max(mut self, m: Option<u16>) -> Self {
        self.max = m; self
    }
    pub fn style(mut self, style: impl Into<Style>) -> Self {
        self.style = style.into(); self
    }
    pub fn text(mut self, text: Vec<T>) -> Self {
        self.source = text;
        self.styles = self.source.iter().map(|_| TextParams::default()).collect();
        self
    }
    pub fn text_styles(
        mut self, text: Vec<T>, get_style: impl Fn(&T) -> TextParams,
    ) -> Self {
        self.styles = text.iter().map(|t| get_style(t)).collect();
        self.source = text;
        self
    }
    pub fn build(self, rect: &Rect) -> Page<T> {
        let (indexes, matrix) = get_indexed_matrix(
            self.edit,
            rect.w().into(), 
            &self.styles, 
            &self.source
        );
        let mut point_view = PointView::from(rect);
        point_view.update(&matrix);
        Page {
            style: self.style,
            edit: self.edit,
            styles: self.styles,
            source: self.source,
            max: self.max,
            point_view,
            indexes, 
            matrix,
        }
    }
}

pub struct Page<T: std::fmt::Display> {
    pub max:        Option<u16>,
    pub style:      Style,
    pub edit:       bool,
    pub point_view: PointView,
    pub styles:     Vec<TextParams>,
    pub source:     Vec<T>,
    pub matrix:     PointMatrix<String>, 
    pub indexes:    Vec<usize>,
}
impl<T: std::fmt::Display> Page<T> {
    pub fn get_index(&self) -> usize {
        self.indexes.get(self.matrix.point.y.head)
            .map(|u| u.clone())
            .unwrap_or(usize::MIN)
    }
    pub fn get_source(&self) -> Option<&T> {
        self.source.get(self.get_index())
    }
    pub fn get_string(&self) -> Option<String> {
        self.matrix.data.get(self.matrix.point.y.head).map(|c| c.join(""))
    }
    pub fn delete(&mut self) {
        self.matrix.delete();
        self.point_view.update(&self.matrix);
    }
    pub fn backspace(&mut self) {
        self.matrix.backspace();
        self.point_view.update(&self.matrix);
    }
    pub fn insert(&mut self, ch: char) {
        self.matrix.insert(String::from(ch));
        self.point_view.update(&self.matrix);
    }
    pub fn move_left(&mut self, delta: usize) {
        self.matrix.move_left(delta);
        self.point_view.update(&self.matrix);
    }
    pub fn move_right(&mut self, delta: usize) {
        self.matrix.move_right(delta);
        self.point_view.update(&self.matrix);
    }
    pub fn move_down(&mut self, delta: usize) {
        self.matrix.move_down(delta);
        self.point_view.update(&self.matrix);
    }
    pub fn move_up(&mut self, delta: usize) {
        self.matrix.move_up(delta);
        self.point_view.update(&self.matrix);
    }
    pub fn get_view(&self, axis: CursorView) -> Vec<(&usize, &Vec<String>)> {
        self.indexes
            .iter()
            .zip(self.matrix.data.iter())
            .skip(axis.scroll)
            .take(usize::from(axis.size))
            .collect()
    }
    pub fn get_debug_hashmap(&self) -> HashMap<&'static str, Box<dyn Debug>> {
        HashMap::from([ 
            ("max", 
             Box::new(format!("{:?}", self.max)) as Box<dyn Debug>),
            ("max_height", 
             Box::new(self.get_max_height()) as Box<dyn Debug>),
            ("display_height", 
             Box::new(self.get_display_height()) as Box<dyn Debug>),
            ("cursor_pos", 
             Box::new(format!("{:?}", self.point_view.pos())) as Box<dyn Debug>),
            ("cursor_x", 
             Box::new(format!("{:?}", self.point_view.get_x_view())) as Box<dyn Debug>
            ),
            ("cursor_y", 
             Box::new(format!("{:?}", self.point_view.get_y_view())) as Box<dyn Debug>
            ),
        ])
    }
    pub fn get_unicode_meta(&self) -> String {
        if let Some(string) = self.matrix.get() {
            let mut s = String::new();
            s.push_str(&format!("string width: {}\nchars:", string.width()));
            for c in string.chars() {
                s.push_str(&format!(
                    "\n  width: {:?}, category: {:?}, emoji: {:?}", 
                    c.width(), 
                    c.general_category(), 
                    c.emoji_status()
                ));
            }
            s
        } else {
            format!("empty")
        }
    }
    pub fn get_param_string(&self) -> String {
        self.source.get(self.get_index()).map(|s| s.to_string()).unwrap_or_default()
    }
    pub fn rebuild(&mut self, rect: &Rect) {
        let linear_head = self.matrix.get_linear_head();
        let (indexes, matrix) = get_indexed_matrix(
            self.edit,
            rect.w().into(), 
            &self.styles, 
            &self.source
        );
        self.indexes = indexes;
        self.matrix = matrix;
        self.matrix.set_linear_head(linear_head);
        self.point_view.resize(&self.matrix, &rect);
    }
    pub fn restyle(&mut self, get_style: impl Fn(&T) -> TextParams) {
        self.styles = self.source.iter().map(|s| get_style(s)).collect();
        self.rebuild(&Rect::from(&self.point_view));
    }
}
impl<T: std::fmt::Display> View for Page<T> {
    fn get_display_height(&self) -> u16 {
        self.point_view.get_height()
    }
    fn get_max_height(&self) -> u16 {
        self.matrix.data.get_max_height().min(self.max.unwrap_or(u16::MAX))
    }
    fn resize(&mut self, rect: &Rect) {
        if self.point_view.get_width() == rect.w() {
            self.point_view.resize(&self.matrix, rect);
        } else {
            self.rebuild(rect);
        }
    }
    fn draw(&self, w: &mut dyn std::io::Write) -> std::io::Result<()> {
        let Pos(mut x, mut y) = self.point_view.pos();
        w
            .queue(cursor::MoveTo(x, y))?
            .queue(style::SetAttribute(style::Attribute::Reset))?
            .queue(&self.style)?;
        for (index, line) in self.get_view(self.point_view.get_y_view()) {
            w.queue(self.styles.get(*index).map(|t| Style::from(t)).unwrap_or_default())?;
            for (u, string) in self.point_view.get_x_view().get_weighted_view(line) {
                for c in string.chars() {
                    w.queue(style::Print(c))?;
                }
                x += u;
            }
            w
                .queue(style::SetAttribute(style::Attribute::Reset))?
                .queue(&self.style)?;
            for _ in x..Rect::from(&self.point_view).x_end() {
                w.queue(style::Print(' '))?;
            }
            x = self.point_view.pos().x(); 
            y += 1; 
            w.queue(cursor::MoveTo(x, y))?;
        }
        w.queue(style::SetAttribute(style::Attribute::Reset))?;
        Ok(())
    }
}
