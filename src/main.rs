use std::io::{Write, stdout};
#[allow(unused_imports)]
use std::net::TcpListener;

use anyhow::Error;
use codecrafters_http_server::reader;

fn main() -> Result<(), Error> {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let request = reader::read_request(&stream)?;
                let response = if request.path == "/" {
                    "HTTP/1.1 200 OK\r\n\r\n"
                } else {
                    "HTTP/1.1 404 Not Found\r\n\r\n"
                };
                print!("{}", response);
                stdout().flush()?;
                stream.write_all(response.as_bytes())?;
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}
