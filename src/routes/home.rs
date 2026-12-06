use crate::http::{self, HttpResponse};
use crate::routing::RouteExec;

pub struct Home;

impl RouteExec for Home {
    fn execute(&self, _params: &[String]) -> HttpResponse {
        http::response::ok(None)
    }
}
