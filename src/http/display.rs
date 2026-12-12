use std::io::{self, Write, stdout};
use std::net::TcpStream;

use crate::http::{ContentType, HttpResponse, Status};

pub fn write_response(response: &HttpResponse, stream: &mut TcpStream) -> io::Result<()> {
    let status_message = get_status_message(&response.status);
    let mut response_str = format!("HTTP/1.1 {status_message}\r\n");
    if let Some(content_type) = &response.content_type {
        let content_type = get_content_type(content_type);
        response_str.push_str(&format!("Content-Type: {content_type}\r\n"));
    }
    if let Some(content_len) = &response.content_len {
        response_str.push_str(&format!("Content-Length: {content_len}\r\n"));
    }
    response_str.push_str("\r\n");
    if let Some(body) = &response.body {
        response_str.push_str(body);
    }
    println!("\n{}\n", response_str);
    stdout().flush()?;
    stream.write_all(response_str.as_bytes())?;
    Ok(())
}

fn get_status_message(status: &Status) -> String {
    match status {
        Status::Ok => String::from("200 OK"),
        Status::NotFound => String::from("404 Not Found"),
        Status::MethodNotAllowed => String::from("405 Method Not Allowed"),
        Status::BadRequest => String::from("400 Bad Request"),
        Status::Created => String::from("201 Created"),
    }
}

fn get_content_type(content_type: &ContentType) -> String {
    match content_type {
        ContentType::TextPlain => String::from("text/plain"),
        ContentType::OctetStream => String::from("application/octet-stream"),
    }
}
