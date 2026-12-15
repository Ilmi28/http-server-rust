use crate::http::{HttpResponse, headers};

const SUPPORTED_SCHEMES: [&str; 1] = ["gzip"];

pub fn is_supported(scheme: &str) -> bool {
    SUPPORTED_SCHEMES.contains(&scheme)
}

pub fn encode(response: &mut HttpResponse, scheme: &str) {
    response.headers.insert(
        String::from(headers::CONTENT_ENCODING),
        String::from(scheme),
    );
}
