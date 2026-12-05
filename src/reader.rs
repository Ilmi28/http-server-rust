use std::io::{BufRead, BufReader};
use std::net::TcpStream;

use anyhow::{Error, anyhow};

use crate::request::{self, HttpRequest};

pub fn read_request(stream: &TcpStream) -> Result<HttpRequest, Error> {
    let mut request = HttpRequest::default();
    let mut reader = BufReader::new(stream);
    let mut line_num: u8 = 1;

    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;

        if line == "\r\n" {
            break;
        } else {
            match_line(line_num, &line, &mut request)?;
        }
        line_num += 1;
    }
    Ok(request)
}

fn match_line(line_num: u8, line: &str, request: &mut HttpRequest) -> Result<(), Error> {
    if line_num == 1 {
        let mut parts = line.trim().split(' ');
        let method = parts.next().unwrap_or_default();
        let path = parts.next().unwrap_or_default();

        request.method = match method {
            request::GET => request::Method::Get,
            request::POST => request::Method::Post,
            _ => return Err(anyhow!("invalid http method")),
        };
        request.path = path.to_string();
    }
    Ok(())
}
