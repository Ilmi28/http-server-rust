use std::fs::{self};

use crate::http;
use crate::routing::RouteExec;

pub struct FilesGet;

impl RouteExec for FilesGet {
    fn execute(&self, ctx: &crate::routing::RouteContext) -> crate::http::HttpResponse {
        if let Some(file_name) = ctx.path_params.first()
            && let Ok(content) = fs::read_to_string(file_name)
        {
            return http::response::file(&content);
        }

        http::response::not_found()
    }
}

pub struct FilesPost;

impl RouteExec for FilesPost {
    fn execute(&self, ctx: &crate::routing::RouteContext) -> http::HttpResponse {
        if let Some(file_name) = ctx.path_params.first()
            && let Some(body) = &ctx.body
        {
            let _ = fs::write(file_name, body);
            return http::response::created();
        }

        http::response::bad_request()
    }
}
