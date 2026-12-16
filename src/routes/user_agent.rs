use crate::http::{headers, response};
use crate::routing::{RouteContext, RouteExec};

pub struct UserAgent;

impl RouteExec for UserAgent {
    fn execute(&self, ctx: &RouteContext) -> crate::http::HttpResponse {
        if let Some(val) = ctx.headers.get(headers::USER_AGENT) {
            return response::ok(Some(val.clone().into_bytes()));
        }

        response::ok(None)
    }
}
