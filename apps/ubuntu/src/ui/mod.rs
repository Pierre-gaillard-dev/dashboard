//! Composants du design system. Aucun métier ici : un composant reçoit des
//! valeurs, pas un ticket.

pub mod dialog;
mod dot;
mod eclipse;
pub mod form;
mod keys;
pub mod markdown;
pub mod markdown_edit;
mod month;
pub mod nav_item;
mod planet;
mod rail;
pub mod skeleton;
mod split;
pub mod text_edit;
pub mod toast;

pub use dot::dot;
pub use eclipse::Eclipse;
pub use keys::keys;
pub use markdown::Markdown;
pub use month::Month;
pub use planet::{Planets, tint};
pub use rail::Rail;
pub use skeleton::Skeleton;
pub use split::Split;
pub use toast::Toast;
