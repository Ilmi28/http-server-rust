use std::io::{self, BufRead, BufReader, Read};
use std::net::TcpStream;

use anyhow::{Error, anyhow};

use crate::http::{self, HttpRequest};

pub enum ConnectionError {
    Continue,
    Break,
}

impl From<anyhow::Error> for ConnectionError {
    fn from(_: anyhow::Error) -> Self {
        ConnectionError::Continue
    }
}

impl From<io::Error> for ConnectionError {
    fn from(_: io::Error) -> Self {
        ConnectionError::Break
    }
}

pub fn read_request(stream: &TcpStream) -> Result<HttpRequest, ConnectionError> {
    let mut request = HttpRequest::default();
    let mut reader = BufReader::new(stream);
    let mut line_num: u8 = 1;

    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line_num == 1 {
            parse_method(&line, &mut request)?;
            line_num += 1;
            continue;
        }

        if line.trim().is_empty() {
            break;
        } else {
            parse_header(&line, &mut request)?;
        }
        line_num += 1;
    }
    if let Some(content_len) = request.headers.get(http::headers::CONTENT_LEN)
        && let Ok(content_len) = content_len.parse::<usize>()
    {
        let mut body: Vec<u8> = vec![0; content_len];
        reader.read_exact(&mut body)?;
        let body = String::from_utf8_lossy(&body);
        request.body = Some(body.to_string());
    }
    Ok(request)
}

fn parse_method(line: &str, request: &mut HttpRequest) -> Result<(), Error> {
    let mut parts = line.trim().split(' ');
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();

    request.method = match method {
        http::GET => http::Method::Get,
        http::POST => http::Method::Post,
        _ => return Err(anyhow!("invalid http method")),
    };
    request.path = path.to_string();
    Ok(())
}

fn parse_header(line: &str, request: &mut HttpRequest) -> Result<(), Error> {
    let parts = line.split_once(":").ok_or(anyhow!("invalid http header"))?;
    let (key, value) = parts;
    request
        .headers
        .insert(key.trim().to_string(), value.trim().to_string());
    Ok(())
}
