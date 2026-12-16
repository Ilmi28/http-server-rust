use std::collections::HashMap;

pub mod encoding;
pub mod headers;
pub mod reader;
pub mod response;
pub mod writer;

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

#[derive(Default)]
pub struct HttpResponse {
    pub status: Status,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
}

pub const GET: &str = "GET";
pub const POST: &str = "POST";
