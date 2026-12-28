// src/network/gopher.rs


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
    Information,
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
            'i' => Ok(Self::Information),
            _ => Err("no".into()),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GopherText {
    pub tag:    GopherTag,
    pub text:   String,
    pub path:   String,
    pub host:   String,
    pub port:   u16,
}
impl std::fmt::Display for GopherText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        self.text.fmt(f)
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
        let path    = segments.next().unwrap().to_string();
        let domain  = segments.next().unwrap().to_string();
        let port    = segments.next().unwrap().parse::<u16>().unwrap();
        Ok(Self { tag, text: string, path: path, host: domain, port })
    }

    // Constructs a `GopherItem` from a known type and `GopherUrl`.
    pub fn from_url(tag: GopherTag, url: &GopherUrl) -> Self {
        Self {
            tag,
            text: String::new(),
            path: url.path.to_string(),
            host: url.host.to_string(),
            port: url.port,
        }
    }

    // Constructs a `GopherItem` from a single-character type code and `GopherUrl`.
    pub fn from_code_and_url(code: char, url: &GopherUrl) -> Self {
        Self::from_url(GopherTag::from_char(code).unwrap(), url)
    }

    // Builds the target URL string for this item (including external `URL:` selectors).
    pub fn url_string(&self) -> String {
        if matches!(self.tag, GopherTag::Information) {
            return String::new();
        }
        if let Some(ext) = self.path.strip_prefix("/URL:") {
            return ext.to_string();
        }
        if let Some(ext) = self.path.strip_prefix("URL:") {
            return ext.to_string();
        }
        let mut url = format!("gopher://{}", self.host);
        if self.port != DEFAULT_GOPHER_PORT {
            url.push(':');
            url.push_str(&self.port.to_string());
        }
        if !self.path.starts_with('/') {
            url.push('/');
        }
        url.push_str(&self.path);
        url
    }
}

pub fn parse_gopher_doc(s: &str) -> Result<Vec<GopherText>, String> {
    let mut v = vec![];
    for l in s.lines() {
        v.push(GopherText::from_str(l)?);
    }
    Ok(v)
}

/// RFC 1436 & RFC 4266 Gopher URL parsing and formatting.

/// Default TCP port for the Gopher protocol.
pub const DEFAULT_GOPHER_PORT: u16 = 70;

/// Represents a parsed Gopher URL (`gopher://host[:port][/selector]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GopherUrl {
    pub host: String,
    pub path: String,
    pub port: u16,
}

impl GopherUrl {
    /// Parses a Gopher URL string with or without the `gopher://` scheme.
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        let without_scheme = trimmed.strip_prefix("gopher://").unwrap_or(trimmed);
        let (host_port, selector) = match without_scheme.find('/') {
            Some(idx) => (&without_scheme[..idx], &without_scheme[idx..]),
            None => (without_scheme, ""),
        };
        let (host, port) = match host_port.rsplit_once(':') {
            Some((h, p)) => match p.parse::<u16>() {
                Ok(parsed_port) => (h, parsed_port),
                Err(_) => (host_port, DEFAULT_GOPHER_PORT),
            },
            None => (host_port, DEFAULT_GOPHER_PORT),
        };
        Self {
            host: host.to_string(),
            port,
            path: selector.to_string(),
        }
    }

    // Constructs a `GopherUrl` from explicit components.
    pub fn from_parts(
        host: impl Into<String>, port: u16, selector: impl Into<String>
    ) -> Self {
        Self {
            host: host.into(),
            port,
            path: selector.into(),
        }
    }

    // Returns the selector stripped of any leading RFC 4266 `/<type>/` 
    // prefix for wire requests.
    pub fn wire_selector(&self) -> &str {
        if self.has_type_prefix() {
            &self.path[2..]
        } else {
            &self.path
        }
    }

    // Returns the RFC 4266 single-character item-type prefix if present 
    // (e.g. `/1/fun` -> `Some('1')`).
    pub fn type_prefix(&self) -> Option<char> {
        let bytes = self.path.as_bytes();
        if bytes.len() >= 3 && bytes[0] == b'/' && bytes[2] == b'/' {
            let code = bytes[1] as char;
            if matches!(
                code,
                '0'..='9' | '+' | 'g' | 'I' | 'T' | 'h' | 'i' | 's' | '?'
            ) {
                return Some(code);
            }
        }
        None
    }

    // Returns `true` if the selector starts with a valid RFC 4266 type prefix.
    pub fn has_type_prefix(&self) -> bool {
        self.type_prefix().is_some()
    }

    // Sets or replaces the RFC 4266 item-type prefix on this URL's selector.
    pub fn set_type_prefix(&mut self, prefix: char) {
        if self.has_type_prefix() {
            let rest = &self.path[3..];
            if rest.is_empty() {
                self.path = format!("/{}/", prefix);
            } else if rest.starts_with('/') {
                self.path = format!("/{}{}", prefix, rest);
            } else {
                self.path = format!("/{}/{}", prefix, rest);
            }
        } else if self.path.is_empty() {
            self.path = format!("/{}/", prefix);
        } else if self.path.starts_with('/') {
            self.path = format!("/{}{}", prefix, self.path);
        } else {
            self.path = format!("/{}/{}", prefix, self.path);
        }
    }

    // Formats the URL string without the `gopher://` scheme.
    // When `include_type_prefix` is `false`, any leading RFC 4266 `/<type>/` prefix is omitted.
    pub fn to_url_string(&self, include_type_prefix: bool) -> String {
        let mut result = self.host.clone();
        if self.port != DEFAULT_GOPHER_PORT {
            result.push(':');
            result.push_str(&self.port.to_string());
        }
        let selector_slice = if self.has_type_prefix() && !include_type_prefix {
            &self.path[3..]
        } else {
            &self.path
        };
        if !selector_slice.is_empty() {
            if selector_slice.starts_with('/') {
                result.push_str(selector_slice);
            } else {
                result.push('/');
                result.push_str(selector_slice);
            }
        }
        result
    }
}
