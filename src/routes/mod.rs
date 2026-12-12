use crate::http;
use crate::routing::{Route, Router};

pub mod echo;
pub mod home;
pub mod user_agent;

pub fn register_routes(registry: &mut Router) -> anyhow::Result<()> {
    registry.register(
        "/",
        Route {
            method: http::Method::Get,
            exec: Box::new(home::Home),
        },
    )?;
    registry.register(
        "/echo/{0}",
        Route {
            method: http::Method::Get,
            exec: Box::new(echo::Echo),
        },
    )?;
    registry.register(
        "/user-agent",
        Route {
            method: http::Method::Get,
            exec: Box::new(user_agent::UserAgent),
        },
    )?;
    Ok(())
}
