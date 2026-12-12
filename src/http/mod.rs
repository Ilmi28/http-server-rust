use std::collections::HashMap;

pub mod display;
pub mod headers;
pub mod reader;
pub mod response;

#[derive(Default, Clone, PartialEq, Copy, Eq, Hash)]
pub enum Method {
    #[default]
    Get,
    Post,
}

#[derive(Default)]
pub enum ContentType {
    #[default]
    TextPlain,
    OctetStream,
}

#[derive(Default)]
pub enum Status {
    #[default]
    Ok,
    NotFound,
    MethodNotAllowed,
    BadRequest,
    Created,
}

#[derive(Default)]
pub struct HttpRequest {
    pub method: Method,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

pub struct HttpResponse {
    pub status: Status,
    pub content_type: Option<ContentType>,
    pub content_len: Option<usize>,
    pub body: Option<String>,
}

pub const GET: &str = "GET";
pub const POST: &str = "POST";
