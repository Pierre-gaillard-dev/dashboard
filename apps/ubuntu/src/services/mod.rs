//! Ce qui parle à l'extérieur de l'app : l'API, Google, le trousseau.
//!
//! Les widgets ne voient que [`session::Session`]. Le reste tourne sur le
//! runtime réseau ([`runtime`]) et ne connaît pas GTK.

mod auth;
mod google;
mod runtime;
pub mod session;
mod token_store;
