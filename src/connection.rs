use std::net::TcpStream;

use anyhow::Error;

use crate::http::reader::ConnectionError;
use crate::http::{self, reader};
use crate::routing::Router;

pub fn handle_connection(stream: &mut TcpStream, router: &Router) -> Result<(), Error> {
    loop {
        let request = reader::read_request(stream);
        match request {
            Ok(request) => {
                let response = router.resolve(&request);
                http::display::write_response(&response, stream)?;
            }
            Err(ConnectionError::Break) => break,
            Err(ConnectionError::Continue) => continue,
        }
    }
    Ok(())
}
