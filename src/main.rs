use std::net::TcpListener;

use anyhow::Error;
use codecrafters_http_server::http::{self, reader};
use codecrafters_http_server::routes;
use codecrafters_http_server::routing::RouteRegistry;

fn main() -> Result<(), Error> {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    let mut route_registry = RouteRegistry::default();
    routes::register_routes(&mut route_registry)?;
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let request = reader::read_request(&stream)?;
                let response = route_registry.resolve(&request.path);
                http::display::write_response(&response, &mut stream)?;
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}
