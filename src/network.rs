// src/network.rs

mod gemini;
mod gopher;
pub use crate::network::gopher::*;
pub use crate::network::gemini::*;

use std::thread;
use std::sync::mpsc;
use std::time::Duration;
use std::io::{Write, Read};
use std::net::{TcpStream, ToSocketAddrs};


pub const GEMINI_MIME: &str = "text/gemini";

pub fn parse_mimetype(text_str: &str) -> Option<&str> {
    text_str.split(";").next()
}

pub struct Request {
    pub url: url::Url,
    pub rx: mpsc::Receiver<Result<Vec<u8>, String>>,
    pub handle: thread::JoinHandle<()>,
}
impl Request {
    pub fn new(
        get_data: impl Fn(url::Url, usize, u64) -> Result<Vec<u8>, String> + Send + 'static,  
        url: url::Url, 
        port: usize, 
        timeout: u64
    ) -> Self {
        let (tx, rx)  = mpsc::channel::<Result<Vec<u8>, String>>();
        let url_clone = url.clone();
        let handle = thread::spawn(
            move || {
                let result = get_data(url, port, timeout);
                tx.send(result).unwrap();
            });
        Self {url: url_clone, rx, handle}
    }
}

// returns response and content
pub fn get_gopher(url: url::Url, port: usize, timeout: u64) -> Result<Vec<u8>, String> {
    let host = url.host_str().unwrap_or("");
    let urlf = format!("{host}:{port}");
    // get connector
    let connector = native_tls::TlsConnector::builder()
        .danger_accept_invalid_hostnames(true)
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    // get socket address from socket address iterator
    let socket_addr = urlf
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or(format!("socket address not found for {}", urlf))?;
    // get tcp stream from socket address
    let tcpstream = TcpStream::connect_timeout(
        &socket_addr, 
        Duration::new(timeout, 0)
    )
        .map_err(|e| e.to_string())?;
    // get stream from tcp stream
    let mut stream = connector.connect(&host, tcpstream)
        .map_err(|e| e.to_string())?;
    // write url to stream
    stream
        .write_all(format!("{}\r\n", url).as_bytes())
        .map_err(|e| e.to_string())?;
    let mut response = vec![];
    stream.read_to_end(&mut response).map_err(|e| e.to_string())?;
    Ok(response)
}

// returns response and content
pub fn get_gemini(url: url::Url, port: usize, timeout: u64) -> Result<Vec<u8>, String> {
    let host = url.host_str().unwrap_or("");
    let urlf = format!("{host}:{port}");
    // get connector
    let connector = native_tls::TlsConnector::builder()
        .danger_accept_invalid_hostnames(true)
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    // get socket address iterator
    let mut addrs_iter = urlf
        .to_socket_addrs()
        .map_err(|e| e.to_string())?;
    // get socket address from socket address iterator
    let socket_addr = addrs_iter
        .next()
        .ok_or(format!("socket address not found for {}", urlf))?;
    // get tcp stream from socket address
    let tcpstream = TcpStream::connect_timeout(
        &socket_addr, 
        Duration::new(timeout, 0)
    )
        .map_err(|e| e.to_string())?;
    // get stream from tcp stream
    let mut stream = connector
        .connect(&host, tcpstream) 
        .map_err(|e| e.to_string())?;
    // write url to stream
    stream
        .write_all(format!("{}\r\n", url).as_bytes())
        .map_err(|e| e.to_string())?;
    // read into response vector
    let mut response = vec![];
    stream
        .read_to_end(&mut response)
        .map_err(|e| e.to_string())?;
    Ok(response)
}

pub fn connect_and_request(url: &GopherUrl, timeout: u64) -> Result<TcpStream, ()> {
    let addr_str = format!("{}:{}", url.host, url.port);
    let mut addrs = addr_str.to_socket_addrs().map_err(|_| ())?;
    let Some(first_addr) = addrs.next() else {return Err(())};
    let mut stream_opt = None;
    for addr in std::iter::once(first_addr).chain(addrs) {
        match TcpStream::connect_timeout(&addr, Duration::new(timeout, 0)) {
            Ok(stream) => {
                stream_opt = Some(stream);
                break;
            }
            Err(err) => _ = Some(err),
        }
    }
    let mut stream = match stream_opt {
        Some(s) => s,
        None => return Err(())
    };
    let _ = stream.set_read_timeout(Some(Duration::new(timeout, 0)));
    let _ = stream.set_write_timeout(Some(Duration::new(timeout, 0)));
    let request = format!("{}\r\n", url.wire_selector());
    stream
        .write_all(request.as_bytes())
        .map_err(|_| ())?;
    stream.flush().map_err(|_| ())?;

    Ok(stream)
}
