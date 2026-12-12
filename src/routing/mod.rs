use anyhow::anyhow;
use std::collections::HashMap;

use crate::http::{self, HttpRequest, HttpResponse};

pub mod parser;

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct RouteKey {
    pub method: http::Method,
    pub path: String,
}

#[derive(Default)]
pub struct Router {
    routes: HashMap<RouteKey, Route>,
}

pub struct Route {
    pub method: http::Method,
    pub exec: Box<dyn RouteExec + Send>,
}

pub struct RouteContext {
    pub method: http::Method,
    pub path_params: Vec<String>,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

pub trait RouteExec: Send + Sync {
    fn execute(&self, ctx: &RouteContext) -> HttpResponse;
}

impl Router {
    pub fn register(&mut self, key: RouteKey, route: Route) -> anyhow::Result<()> {
        if self.get(&key).is_none() {
            self.routes.insert(key, route);
            Ok(())
        } else {
            Err(anyhow!(format!("Routing duplicate detected: {}", key.path)))
        }
    }

    pub fn get(&self, key: &RouteKey) -> Option<(String, &Route)> {
        let mut matches: Vec<String> = self.routes.keys().cloned().map(|m| m.path).collect();
        let parts = key.path.split('/');
        let parts_count = parts.clone().count();
        for (i, part) in parts.enumerate() {
            matches = parser::extract_matches(matches, part, i)
        }

        for match_route in matches {
            let match_route_count = match_route.split('/').count();
            if let Some(value) = self.routes.get(&RouteKey {
                method: key.method,
                path: match_route.clone(),
            }) && match_route_count == parts_count
            {
                return Some((match_route, value));
            }
        }

        None
    }

    pub fn resolve(&self, request: &HttpRequest) -> HttpResponse {
        if let Some(target_route) = self.get(&RouteKey {
            method: request.method,
            path: request.path.clone(),
        }) {
            let (target_route, route) = target_route;
            if route.method != request.method {
                return http::response::method_not_allowed();
            }
            let params = parser::extract_params(&request.path, &target_route);
            let ctx = RouteContext {
                method: request.method,
                path_params: params,
                headers: request.headers.clone(),
                body: request.body.clone(),
            };
            let response = route.exec.execute(&ctx);
            return response;
        }

        http::response::not_found()
    }
}
