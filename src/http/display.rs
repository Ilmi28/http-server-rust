use std::io::{self, Write, stdout};
use std::net::TcpStream;

use crate::http::{HttpResponse, Status};

pub fn write_response(response: &HttpResponse, stream: &mut TcpStream) -> io::Result<()> {
    let status_message = get_status_message(&response.status);
    let mut response_str = format!("HTTP/1.1 {status_message}\r\n");

    for header in &response.headers {
        let (k, v) = header;
        response_str.push_str(&format!("{k}: {v}\r\n"));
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
