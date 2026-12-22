//! Objets de données affichés par l'interface. Ce sont des GObject : les
//! listes de GTK n'acceptent que cela, et leurs propriétés se lient aux widgets.

mod project;

pub use project::Project;
