#[derive(Default)]
pub enum Method {
    #[default]
    Get,
    Post,
}

#[derive(Default)]
pub struct HttpRequest {
    pub method: Method,
    pub path: String,
}

pub const GET: &str = "GET";
pub const POST: &str = "POST";
