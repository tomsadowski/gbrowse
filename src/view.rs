// src/view.rs

mod page;
mod dialog;
mod frame;
mod color;

use crate::primitives::{
    Rect, 
    PointMatrix,
    PointView,
};
pub use color::Style;
pub use frame::{
    MarginParams,
    BorderParams, 
    FrameParams, 
    Frame, 
};
pub use page::{
    TextParams, 
    PageParams, 
    Page, 
};
pub use dialog::{
    DialogType, 
    Dialog,
};
use crossterm::{
    QueueableCommand, 
    cursor, 
    style,
};


pub trait View {
    fn resize(&mut self, _: &Rect) {}
    fn draw(&self, _: &mut dyn std::io::Write) -> std::io::Result<()> {Ok(())}
    fn get_display_height(&self) -> u16 {0}
    fn get_max_height(&self) -> u16 {0}
}
impl<T> View for Vec<T> {
    fn get_max_height(&self) -> u16 {
        u16::try_from(self.len()).unwrap_or(u16::MAX)
    }
}
impl<T> View for PointMatrix<T> {
    fn get_max_height(&self) -> u16 {
        self.data.get_max_height() 
    }
}
impl View for PointView {
  fn draw(&self, w: &mut dyn std::io::Write) -> std::io::Result<()> {
      w
          .queue(cursor::MoveTo(self.get_x_cursor(), self.get_y_cursor()))?
          .queue(cursor::Show)?;
      Ok(())
  }
}
impl View for Rect {
    fn draw(&self, w: &mut dyn std::io::Write) -> std::io::Result<()> {
        w
            .queue(cursor::MoveTo(self.x, self.y))?
            .queue(style::SetAttribute(style::Attribute::Reset))?;
        for y in self.y_range() {
            w.queue(cursor::MoveTo(self.x, y))?;
            for _ in self.x_range() {
                w.queue(style::Print(' '))?;
            }
        }
        Ok(())
    }
}

pub fn fill(rect: &Rect, view: &dyn View, w: &mut dyn std::io::Write) 
    -> std::io::Result<()> 
{
    rect.shift_north(
        view.get_display_height().min(rect.h()).saturating_sub(1) as i16 * -1
    ).draw(w)
}

pub fn get_display_bounds(rect: &Rect, views: &Vec<&dyn View>) -> Vec<Rect> {
    let mut remaining = rect.clone();
    let mut vec: Vec<Rect> = vec![];
    let mut views = views.iter();
    while let Some(view) = views.next() {
        if remaining.h > 0 {
            let view_height = view.get_max_height().min(remaining.h);
            let mut current = remaining.clone();
            current.h = view_height;
            vec.push(current);
            remaining = remaining.shift_north((view_height as i16) * -1);
        } else {
            vec.push(remaining);
        }
    }
    vec
}

pub fn resize_views(rect: &Rect, views: &mut Vec<&mut dyn View>) {
    let bounds = get_display_bounds(&rect, 
        &views.iter().map(|v| &**v).collect()
    );
    for (view, bound) in views.iter_mut().zip(bounds.iter()) {
        view.resize(&bound);
    }
}
