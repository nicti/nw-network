//! Concrete network message payloads.

pub mod actor_mover;
#[cfg(test)]
mod chat;
pub mod client_input;
pub mod component_pair;
pub mod contracts;
#[cfg(test)]
mod cutscene;
#[cfg(test)]
mod entitlement;
#[cfg(test)]
mod fast_travel;
#[cfg(test)]
mod guilds;
#[cfg(test)]
mod objectives;
pub mod registration;
#[cfg(test)]
mod request_id;
#[cfg(test)]
mod server_context;

pub use crate::generated_messages::CheckMovementStatusMsg;
pub use registration::{
    AuthToken, ClientVersionTokenMap, ConnTicket, EntityId, ImpersonatedValues, LoginToken,
    RegistrationRequestV3Msg, TypeIndexCrc,
};
