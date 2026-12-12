use anyhow::anyhow;
use std::collections::HashMap;

use crate::http::{self, HttpRequest, HttpResponse};

pub mod parser;

#[derive(Default)]
pub struct Router {
    routes: HashMap<String, Route>,
}

pub struct Route {
    pub method: http::Method,
    pub exec: Box<dyn RouteExec + Send>,
}

pub struct RouteContext {
    pub method: http::Method,
    pub path_params: Vec<String>,
    pub headers: HashMap<String, String>,
}

pub trait RouteExec: Send + Sync {
    fn execute(&self, ctx: &RouteContext) -> HttpResponse;
}

impl Router {
    pub fn register(&mut self, path: &str, route: Route) -> anyhow::Result<()> {
        if self.get(path).is_none() {
            self.routes.insert(path.to_string(), route);
            Ok(())
        } else {
            Err(anyhow!("Routing duplicate detected: {path}"))
        }
    }

    pub fn get(&self, route: &str) -> Option<(&str, &Route)> {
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
                return Some((k.as_str(), v));
            }
        }

        None
    }

    pub fn resolve(&self, request: &HttpRequest) -> HttpResponse {
        if let Some(target_route) = self.get(&request.path) {
            let (target_route, route) = target_route;
            if route.method != request.method {
                return http::response::method_not_allowed();
            }
            let params = parser::extract_params(&request.path, target_route);
            let ctx = RouteContext {
                method: request.method.clone(),
                path_params: params,
                headers: request.headers.clone(),
            };
            let response = route.exec.execute(&ctx);
            return response;
        }

        http::response::not_found()
    }
}
