use std::io::{BufRead, BufReader};
use std::net::TcpStream;

use anyhow::{Error, anyhow};

use crate::http::{self, HttpRequest};

pub fn read_request(stream: &TcpStream) -> Result<HttpRequest, Error> {
    let mut request = HttpRequest::default();
    let mut reader = BufReader::new(stream);
    let mut line_num: u8 = 1;

    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        print!("{line}");
        if line_num == 1 {
            parse_method(&line, &mut request)?;
            line_num += 1;
            continue;
        }

        if line == "\r\n" {
            break;
        } else {
            parse_header(&line, &mut request)?;
        }
        line_num += 1;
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
