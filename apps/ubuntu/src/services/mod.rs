//! Ce qui parle à l'extérieur de l'app : l'API, Google, le trousseau.
//!
//! Les widgets voient la session ([`session::Session`]) et les services de
//! données ([`projects::Projects`], [`board::Board`]). Le reste tourne sur le
//! runtime réseau ([`runtime`]) et ne connaît pas GTK.

mod auth;
pub mod board;
mod google;
pub mod projects;
mod runtime;
pub mod session;
mod token_store;
