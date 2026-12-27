// src/app/dialog_builder.rs

use crate::{
    primitives::Rect,
    config::UserConfig, 
    view::{
        View,
        FrameParams,
        PageParams,
        Dialog,
        DialogType,
    },
};


pub struct DialogBuilder<'a> {
    params:      &'a UserConfig, 
    frame:       FrameParams,
    dialog_type: DialogType,
    prompt:      Option<PageParams<String>>,
    body:        Option<PageParams<String>>,
}
impl<'a> From<&'a UserConfig> for DialogBuilder<'a> {
    fn from(params: &'a UserConfig) -> Self {
        Self {
            frame: params.style.get_dialog_frame_params(),
            prompt: None,
            body: None,
            dialog_type: DialogType::Flash,
            params
        }
    }
}
impl<'a> DialogBuilder<'a> { 
    pub fn prompt(mut self, prompt: &str) -> Self {
        self.prompt = Some(
            PageParams::new()
                .text(vec![prompt.to_string()])
                .style(&self.params.style.dialog_prompt)
                .max(Some(2))
        );
        self
    }

    pub fn ack(mut self) -> Self {
        if let Some(prompt) = self.prompt {
            self.prompt = Some(prompt.style(&self.params.style.dialog_body).max(None));
        }
        self.body = Some(
            PageParams::new()
                .text(vec![format!("Press any key to acknowledge")])
                .style(&self.params.style.dialog_prompt)
                .max(Some(2))
        );
        self.dialog_type = DialogType::Ack;
        self
    }

    pub fn ask(mut self) -> Self {
        let guide = format!(
            "{} yes {} no", self.params.keys.yes, self.params.keys.no
        );
        if let Some(prompt) = self.prompt {
            self.prompt = Some(prompt.style(&self.params.style.dialog_body).max(None));
        }
        self.body = Some(
            PageParams::new()
                .text(vec![guide])
                .style(&self.params.style.dialog_prompt)
                .max(Some(2))
        );
        self.dialog_type = DialogType::Ask;
        self
    }

    pub fn edit(mut self, text: &str) -> Self {
        self.body = Some(
            PageParams::new()
                .text(vec![text.to_string()])
                .style(&self.params.style.dialog_body)
                .edit(true)
        );
        self.dialog_type = DialogType::Edit;
        self
    }

    pub fn select(mut self, options: Vec<String>) -> Self {
        self.body = Some(
            PageParams::new()
                .text(options)
                .style(&self.params.style.dialog_body)
        );
        self.dialog_type = DialogType::Select;
        self
    }

    pub fn build(self, rect: &Rect) -> Dialog {
        let frame = self.frame.build_from_outer(rect);
        let mut rect = rect.clone();
        let mut views: Vec<_> = vec![];
        let mut params = vec![];
        if let Some(page) = self.prompt {
            params.push(page);
        }
        if let Some(page) = self.body {
            params.push(page);
        }
        for param in params.into_iter() {
            let v = param.build(&rect);
            let vheight = v.get_display_height().min(rect.h());
            rect = rect.shift_north((vheight as i16) * -1);
            views.push(v);
        }
        let mut inner = frame.inner_rect.clone();
        inner.h = views.iter().map(|v| v.get_display_height()).sum();
        let frame = self.frame.build_from_inner(&inner);
        Dialog {
            frame, 
            dlg_type: self.dialog_type.clone(), 
            body: views.pop(),
            prompt: views.pop(),
        }
    }
}
