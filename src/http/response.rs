use crate::http::ContentType::{OctetStream, TextPlain};
use crate::http::{self, HttpResponse};

pub fn ok(body: Option<String>) -> HttpResponse {
    HttpResponse {
        status: http::Status::Ok,
        content_type: Some(TextPlain),
        content_len: Some(body.clone().unwrap_or_default().len()),
        body,
    }
}

pub fn file(content: &str) -> HttpResponse {
    HttpResponse {
        status: http::Status::Ok,
        content_type: Some(OctetStream),
        content_len: Some(content.len()),
        body: Some(content.to_string()),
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

pub fn bad_request() -> HttpResponse {
    HttpResponse {
        status: http::Status::BadRequest,
        content_type: None,
        content_len: None,
        body: None,
    }
}

pub fn created() -> HttpResponse {
    HttpResponse {
        status: http::Status::Created,
        content_type: None,
        content_len: None,
        body: None,
    }
}
