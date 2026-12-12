use std::fs::{self};

use crate::http;
use crate::routing::RouteExec;

pub struct Files;

impl RouteExec for Files {
    fn execute(&self, ctx: &crate::routing::RouteContext) -> crate::http::HttpResponse {
        if let Some(file_name) = ctx.path_params.first()
            && let Ok(content) = fs::read_to_string(file_name)
        {
            return http::response::file(&content);
        }

        http::response::not_found()
    }
}
