use std::io::{self, Write, stdout};
use std::net::TcpStream;

use crate::http::{HttpResponse, Status};

pub fn write_response(response: &HttpResponse, stream: &mut TcpStream) -> io::Result<()> {
    let status_message = get_status_message(&response.status);
    let mut response_buf: Vec<u8> = Vec::new();
    write!(response_buf, "HTTP/1.1 {status_message}\r\n")?;

    for header in &response.headers {
        let (k, v) = header;
        write!(response_buf, "{k}: {v}\r\n")?;
    }
    write!(response_buf, "\r\n")?;
    if let Some(body) = &response.body {
        response_buf.extend_from_slice(body);
    }
    println!("\n{}\n", String::from_utf8_lossy(&response_buf));
    stdout().flush()?;
    stream.write_all(&response_buf)?;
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
