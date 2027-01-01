//! Ce qui parle à l'extérieur de l'app : l'API, Google, le trousseau.
//!
//! Les widgets voient la session ([`session::Session`]), l'état de son lien
//! avec le serveur ([`link::Link`]) et les services de données
//! ([`projects::Projects`], [`board::Board`], [`attachments::Attachments`],
//! [`devices::Devices`]). Le reste tourne sur le
//! runtime réseau ([`runtime`]) et ne connaît pas GTK.

pub mod attachments;
mod auth;
pub mod board;
pub mod devices;
mod google;
pub mod link;
pub mod projects;
mod runtime;
pub mod session;
mod token_store;
