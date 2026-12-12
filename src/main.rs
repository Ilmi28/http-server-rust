use std::io::{Write, stdout};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use anyhow::Error;
use codecrafters_http_server::routing::Router;
use codecrafters_http_server::{init, routes};

fn main() -> Result<(), Error> {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    init::init_args()?;
    print!("\nListening on http://localhost:4221\n");
    stdout().flush()?;
    let mut router = Router::default();
    routes::register_routes(&mut router)?;
    let router = Arc::new(router);
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let router = Arc::clone(&router);
        thread::spawn(move || init::init_connection(&mut stream, &router));
    }

    Ok(())
}
