use crate::http::{self, HttpResponse, headers};
use std::collections::HashMap;

pub fn ok(body: Option<String>) -> HttpResponse {
    HttpResponse {
        status: http::Status::Ok,
        headers: HashMap::new(),
        body,
    }
}

pub fn file(content: &str) -> HttpResponse {
    HttpResponse {
        status: http::Status::Ok,
        headers: HashMap::from([(
            String::from(headers::CONTENT_TYPE),
            String::from(headers::OCTET_STREAM),
        )]),
        body: Some(content.to_string()),
    }
}

pub fn not_found() -> HttpResponse {
    HttpResponse {
        status: http::Status::NotFound,
        headers: HashMap::new(),
        body: None,
    }
}

pub fn method_not_allowed() -> HttpResponse {
    HttpResponse {
        status: http::Status::MethodNotAllowed,
        headers: HashMap::new(),
        body: None,
    }
}

pub fn bad_request() -> HttpResponse {
    HttpResponse {
        status: http::Status::BadRequest,
        headers: HashMap::new(),
        body: None,
    }
}

pub fn created() -> HttpResponse {
    HttpResponse {
        status: http::Status::Created,
        headers: HashMap::new(),
        body: None,
    }
}
