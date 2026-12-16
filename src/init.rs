use std::net::TcpStream;
use std::{env, io};

use anyhow::Error;

use crate::http::reader::ConnectionError;
use crate::http::{self, encoding, headers, reader};
use crate::routing::Router;

pub fn init_connection(stream: &mut TcpStream, router: &Router) -> Result<(), Error> {
    loop {
        let request = reader::read_request(stream);
        match request {
            Ok(request) => {
                let mut response = router.resolve(&request);
                headers::append_headers(&request, &mut response);
                if let Some(schemes) = request.headers.get(http::headers::ACCEPT_ENCODING)
                    && let Some(scheme) = encoding::get_supported(schemes)
                {
                    encoding::encode(&mut response, &scheme);
                }
                http::writer::write_response(&response, stream)?;
                if let Some(val) = request.headers.get(headers::CONNECTION)
                    && val == "close"
                {
                    break;
                }
            }
            Err(ConnectionError::Break) => break,
            Err(ConnectionError::Continue) => continue,
        }
    }
    Ok(())
}

pub fn init_args() -> io::Result<()> {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--directory"
            && let Some(path) = args.next()
        {
            env::set_current_dir(path)?;
        }
    }
    Ok(())
}
