// src/protocol.rs

mod network;
mod gemini;
mod gopher;

pub use crate::protocol::{
    network::{
        Request,
        get_data,
        parse_mimetype,
    },
    gopher::{
        GopherTag,
        GopherText,
        parse_gopher_doc,
    },
    gemini::{
        parse_gemini_doc,
        GemTag, 
        GemText, 
        Status, 
        StatusText, 
    },
};

pub const GEMINI_MIME: &str = "text/gemini";
