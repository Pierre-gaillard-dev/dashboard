//! Les tokens dont le code Rust a besoin, générés par `build.rs` depuis
//! `docs/design-tokens.json`. Tous les autres vivent dans la CSS.

#![allow(dead_code)]

include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
