use crate::http::HttpResponse;

//REQUEST
pub const USER_AGENT: &str = "User-Agent";
pub const ACCEPT_ENCODING: &str = "Accept-Encoding";

//RESPONSE
pub const CONTENT_LEN: &str = "Content-Length";
pub const CONTENT_TYPE: &str = "Content-Type";
pub const CONTENT_ENCODING: &str = "Content-Encoding";

//Content Type
pub const TEXT_PLAIN: &str = "text/plain";
pub const OCTET_STREAM: &str = "application/octet-stream";

pub fn append_headers(response: &mut HttpResponse) {
    if !response.headers.contains_key(CONTENT_TYPE) && response.body.is_some() {
        response
            .headers
            .insert(String::from(CONTENT_TYPE), String::from(TEXT_PLAIN));
    }

    if let Some(body) = &response.body {
        response
            .headers
            .insert(String::from(CONTENT_LEN), format!("{}", body.len()));
    }
}
