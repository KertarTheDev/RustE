//! Physical terminal frontend for the independent runtime/provider/file journal.
//! Only an echo tool and the explicitly selected journal path are writable.
#[cfg(unix)]
#[path = "durable_chat/app.rs"]
mod app;
fn main() -> local_agent_core::Result<()> {
    #[cfg(unix)]
    {
        app::run()
    }
    #[cfg(not(unix))]
    {
        local_agent_core::fail("The durable chat terminal requires Unix")
    }
}
