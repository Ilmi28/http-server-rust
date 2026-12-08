use crate::routing::RouteRegistry;

pub mod echo;
pub mod home;
pub mod user_agent;

pub fn register_routes(registry: &mut RouteRegistry) -> anyhow::Result<()> {
    registry.register("/", Box::new(home::Home))?;
    registry.register("/echo/{0}", Box::new(echo::Echo))?;
    registry.register("/user-agent", Box::new(user_agent::UserAgent))?;
    Ok(())
}
