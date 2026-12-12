use crate::http;
use crate::routing::{Route, RouteKey, Router};

pub mod echo;
pub mod files;
pub mod home;
pub mod user_agent;

pub fn register_routes(registry: &mut Router) -> anyhow::Result<()> {
    registry.register(
        RouteKey {
            path: String::from("/"),
            method: http::Method::Get,
        },
        Route {
            method: http::Method::Get,
            exec: Box::new(home::Home),
        },
    )?;
    registry.register(
        RouteKey {
            path: String::from("/echo/{0}"),
            method: http::Method::Get,
        },
        Route {
            method: http::Method::Get,
            exec: Box::new(echo::Echo),
        },
    )?;
    registry.register(
        RouteKey {
            path: String::from("/user-agent"),
            method: http::Method::Get,
        },
        Route {
            method: http::Method::Get,
            exec: Box::new(user_agent::UserAgent),
        },
    )?;
    registry.register(
        RouteKey {
            path: String::from("/files/{0}"),
            method: http::Method::Get,
        },
        Route {
            method: http::Method::Get,
            exec: Box::new(files::FilesGet),
        },
    )?;
    registry.register(
        RouteKey {
            path: String::from("/files/{0}"),
            method: http::Method::Post,
        },
        Route {
            method: http::Method::Post,
            exec: Box::new(files::FilesPost),
        },
    )?;
    Ok(())
}
