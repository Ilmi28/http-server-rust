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
    response.headers.insert(
        String::from(headers::CONTENT_ENCODING),
        String::from(scheme),
    );
}
