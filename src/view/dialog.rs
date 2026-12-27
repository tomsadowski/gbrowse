// src/view/dialog.rs

use crate::{
    primitives::Rect,
    config::{
        UserConfig
    }, 
    view::{
        resize_views, 
        View, 
        Page,
        FrameParams,
        Frame,
        PageParams,
    },
};
use std::fmt::Debug;
use std::collections::HashMap;


#[derive(Debug, Clone)]
pub enum DialogType {
    Ack, 
    Ask, 
    Edit, 
    Select,
    Flash,
}

pub struct Dialog {
    pub frame:      Frame,
    pub dlg_type:   DialogType,
    pub prompt:     Option<Page<String>>,
    pub body:       Option<Page<String>>,
}
impl View for Dialog {
    fn get_max_height(&self) -> u16 {
        self.prompt.as_ref().map(|p| p.get_max_height()).unwrap_or(0)
            + self.body.as_ref().map(|p| p.get_max_height()).unwrap_or(0)
            + (self.frame.screen.h - self.frame.inner_rect.h)
    }

    fn get_display_height(&self) -> u16 {
        self.frame.get_display_height()
    }

    fn draw(&self, w: &mut dyn std::io::Write) -> std::io::Result<()> {
        self.frame.draw(w)?;
        if let Some(page) = &self.prompt {
            page.draw(w)?;
        }
        if let Some(page) = &self.body {
            page.draw(w)?;
        }
        Ok(())
    }

    fn resize(&mut self, rect: &Rect) {
        let frame = self.frame.params.build_from_outer(rect);
        resize_views(
            &frame.inner_rect, 
            &mut self.get_view_list_mut()
        );
        let mut inner_rect = frame.inner_rect.clone();
        inner_rect.h = 
            self.prompt.as_ref().map(|p| p.get_display_height()).unwrap_or(0)
            + self.body.as_ref().map(|p| p.get_display_height()).unwrap_or(0);
        self.frame = self.frame.params.build_from_inner(&inner_rect);
    }
}
impl Dialog {
    pub fn get_view_list_mut<'a>(&'a mut self) -> Vec<&'a mut dyn View> {
        let mut v = vec![];
        if let Some(page) = self.prompt.as_mut() {
            v.push(page as &mut dyn View);
        }
        if let Some(page) = self.body.as_mut() {
            v.push(page as &mut dyn View);
        }
        v
    }

    pub fn get_debug_hashmap(&self) -> HashMap<&'static str, Box<dyn Debug>> {
        let mut map = HashMap::new();
        map.insert("max", Box::new(self.dlg_type.clone()) as Box<dyn Debug>);
        map.insert("max_height", Box::new(self.get_max_height()) as Box<dyn Debug>);
        map.insert("display_height", Box::new(self.get_display_height()) as Box<dyn Debug>);
        map.insert("frame", Box::new(self.frame.get_debug_hashmap()) as Box<dyn Debug>);
        if let Some(page) = &self.prompt {
            map.insert("prompt", Box::new(page.get_debug_hashmap()) as Box<dyn Debug>);
        }
        if let Some(page) = &self.body {
            map.insert("body", Box::new(page.get_debug_hashmap()) as Box<dyn Debug>);
        }
        map
    }
}
