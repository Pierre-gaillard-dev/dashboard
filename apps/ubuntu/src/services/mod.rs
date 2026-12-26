//! Ce qui parle à l'extérieur de l'app : l'API, Google, le trousseau.
//!
//! Ces modules tournent sur le runtime réseau et ne connaissent pas GTK.

mod auth;
mod google;
mod token_store;
