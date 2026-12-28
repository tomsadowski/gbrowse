// src/app/gopher.rs

use crate::primitives::util;



#[derive(Clone, PartialEq, Debug)]
pub enum GopherTag {
    File,
    Directory,
    CsoPhoneBook,
    Error, 
    BinHexMac,
    DosBinArchive,
    UnixUuEncoded,
    IndexSearch,
    TextBasedTelnet,
    BinaryFile,
    RedundantServer,
    TextBasedTn3270,
    Gif,
    Image,
} 
impl GopherTag {
    pub fn from_char(c: char) -> Result<Self, String> {
        match c {
            '0' => Ok(Self::File),
            '1' => Ok(Self::Directory),
            '2' => Ok(Self::CsoPhoneBook),
            '3' => Ok(Self::Error),
            '4' => Ok(Self::BinHexMac),
            '5' => Ok(Self::DosBinArchive),
            '6' => Ok(Self::UnixUuEncoded),
            '7' => Ok(Self::IndexSearch),
            '8' => Ok(Self::TextBasedTelnet),
            '9' => Ok(Self::BinaryFile),
            '+' => Ok(Self::RedundantServer),
            'T' => Ok(Self::TextBasedTn3270),
            'g' => Ok(Self::Gif),
            'I' => Ok(Self::Image),
            _ => Err("no".into()),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GopherText {
    pub tag:    GopherTag,
    pub string: String,
    pub path:   String,
    pub domain: String,
    pub port:   usize,
}
impl std::fmt::Display for GopherText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        self.string.fmt(f)
    }
}
impl GopherText {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let mut segments = s.split('\t');
        let (tag, string) = {
            let mut chars = segments.next().unwrap().chars();
            let tag = GopherTag::from_char(chars.next().unwrap())?;
            let string = chars.collect::<String>();
            (tag, string)
        };
        let path = segments.next().unwrap().to_string();
        let domain = segments.next().unwrap().to_string();
        let port = segments.next().unwrap().parse::<usize>().unwrap();
        Ok(Self { tag, string, path, domain, port })
    }
}

pub fn parse_gopher_doc(s: &str) -> Result<Vec<GopherText>, String> {
    let mut v = vec![];
    for l in s.lines() {
        v.push(GopherText::from_str(l)?);
    }
    Ok(v)
}
