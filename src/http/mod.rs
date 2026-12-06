pub mod display;
pub mod reader;
pub mod response;

#[derive(Default)]
pub enum Method {
    #[default]
    Get,
    Post,
}

#[derive(Default)]
pub enum ContentType {
    #[default]
    TextPlain,
}

#[derive(Default)]
pub enum Status {
    #[default]
    Ok,
    NotFound,
}

#[derive(Default)]
pub struct HttpRequest {
    pub method: Method,
    pub path: String,
}

pub struct HttpResponse {
    pub status: Status,
    pub content_type: Option<ContentType>,
    pub content_len: Option<usize>,
    pub body: Option<String>,
}

pub const GET: &str = "GET";
pub const POST: &str = "POST";
