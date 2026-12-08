use crate::http::{self, HttpResponse};
use crate::routing::{RouteContext, RouteExec};

pub struct Home;

impl RouteExec for Home {
    fn execute(&self, _ctx: &RouteContext) -> HttpResponse {
        http::response::ok(None)
    }
}
