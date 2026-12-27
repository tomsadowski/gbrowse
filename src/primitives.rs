// src/primitives.rs

mod rect;
mod cursor;
pub mod util;

pub use rect::{
    Pos, 
    Dim, 
    Rect,
};
pub use cursor::{
    Cursor, 
    CursorVec, 
    Point,
    PointMatrix, 
    CursorView,
    PointView,
};
