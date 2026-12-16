use crate::http::{self, HttpResponse};
use crate::routing::{RouteContext, RouteExec};

pub struct Echo;

impl RouteExec for Echo {
    fn execute(&self, ctx: &RouteContext) -> HttpResponse {
        http::response::ok(ctx.path_params.first().map(|s| s.as_bytes().to_vec()))
    }
}
