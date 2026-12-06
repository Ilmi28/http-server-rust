use crate::http::{self, HttpResponse};
use crate::routing::RouteExec;

pub struct Echo;

impl RouteExec for Echo {
    fn execute(&self, params: &[String]) -> HttpResponse {
        http::response::ok(params.first().cloned())
    }
}
