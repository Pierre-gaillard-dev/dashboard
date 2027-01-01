//! Objets de données affichés par l'interface. Ceux qui vont dans une liste
//! sont des GObject : les listes de GTK n'acceptent que cela.

mod attachment;
mod project;
mod ticket;

pub use attachment::{Attachment, icon as attachment_icon, is_image, weight};

pub use project::{
    BlocDraft, BlocText, Change, DeletedProject, NewProject, PROJECT_COLORS, Project, ProjectBloc,
    ProjectContents, ProjectInfo, ProjectSpan, ProjectText, Stack, Summary, color_hint, free_color,
};
pub use ticket::{Category, Feature, Priority, Ticket, TicketData};
