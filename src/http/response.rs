use crate::http::ContentType::TextPlain;
use crate::http::{self, HttpResponse};

pub fn ok(body: Option<String>) -> HttpResponse {
    HttpResponse {
        status: http::Status::Ok,
        content_type: Some(TextPlain),
        content_len: Some(body.clone().unwrap_or_default().len()),
        body,
    }
}

pub fn not_found() -> HttpResponse {
    HttpResponse {
        status: http::Status::NotFound,
        content_type: None,
        content_len: None,
        body: None,
    }
}

pub fn method_not_allowed() -> HttpResponse {
    HttpResponse {
        status: http::Status::MethodNotAllowed,
        content_type: None,
        content_len: None,
        body: None,
    }
}
