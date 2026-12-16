use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::http::{HttpResponse, headers};

const SUPPORTED_SCHEMES: [&str; 1] = ["gzip"];

pub fn get_supported(schemes: &str) -> Option<String> {
    let schemes = schemes.split(',');
    for scheme in schemes {
        let scheme = scheme.trim();
        if SUPPORTED_SCHEMES.contains(&scheme) {
            return Some(String::from(scheme));
        }
    }
    None
}

pub fn encode(response: &mut HttpResponse, scheme: &str) {
    if let Some(body) = response.body.to_owned() {
        response.headers.insert(
            String::from(headers::CONTENT_ENCODING),
            String::from(scheme),
        );
        if scheme == "gzip" {
            let mut e = GzEncoder::new(Vec::new(), Compression::default());
            e.write_all(&body).unwrap();
            response.body = Some(e.finish().unwrap())
        }
        response.headers.insert(
            String::from(headers::CONTENT_LEN),
            format!("{}", response.body.as_ref().unwrap().len()),
        );
    }
}
