use anyhow::anyhow;
use std::collections::HashMap;

use crate::http::{self, HttpRequest, HttpResponse};

pub mod parser;

#[derive(Default)]
pub struct RouteRegistry {
    routes: HashMap<String, Box<dyn RouteExec>>,
}

pub struct RouteContext {
    pub path_params: Vec<String>,
    pub headers: HashMap<String, String>,
}

pub trait RouteExec {
    fn execute(&self, ctx: &RouteContext) -> HttpResponse;
}

impl RouteRegistry {
    pub fn register(&mut self, path: &str, route_exec: Box<dyn RouteExec>) -> anyhow::Result<()> {
        if self.get(path).is_none() {
            self.routes.insert(path.to_string(), route_exec);
            Ok(())
        } else {
            Err(anyhow!("Routing duplicate detected: {path}"))
        }
    }

    pub fn get(&self, route: &str) -> Option<(&str, &dyn RouteExec)> {
        let mut matches: Vec<String> = self.routes.keys().cloned().collect();
        let parts = route.split('/');
        let parts_count = parts.clone().count();
        for (i, part) in parts.enumerate() {
            matches = parser::extract_matches(matches, part, i)
        }

        if matches.len() == 1 {
            let found = matches.into_iter().next()?;
            if found.split('/').count() == parts_count {
                let (k, v) = self.routes.get_key_value(&found)?;
                return Some((k.as_str(), v.as_ref()));
            }
        }

        None
    }

    pub fn resolve(&self, request: &HttpRequest) -> HttpResponse {
        if let Some(target_route) = self.get(&request.path) {
            let (target_route, exec) = target_route;
            let params = parser::extract_params(&request.path, target_route);
            let ctx = RouteContext {
                path_params: params,
                headers: request.headers.clone(),
            };
            let response = exec.execute(&ctx);
            return response;
        }

        http::response::not_found()
    }
}
