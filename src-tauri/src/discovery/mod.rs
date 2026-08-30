mod manual;
mod model;
mod registry;
mod service;

pub use model::{DiscoveryMethod, DiscoverySnapshot, NearbyDevice};
pub(crate) use service::{DiscoveryError, DiscoveryService};
