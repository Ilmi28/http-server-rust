use crate::routing::RouteRegistry;

pub mod echo;
pub mod home;

pub fn register_routes(registry: &mut RouteRegistry) -> anyhow::Result<()> {
    registry.register("/", Box::new(home::Home))?;
    registry.register("/echo/{0}", Box::new(echo::Echo))?;
    Ok(())
}
