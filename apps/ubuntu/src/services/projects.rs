//! Les projets du propriétaire, lus depuis l'API.

use std::cell::{Cell, OnceCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::board::{LoadState, arrange, heard};
use super::session::Session;
use crate::api;
use crate::models::{Project, ProjectBloc, ProjectInfo, ProjectText, color_at};

/// La langue dans laquelle l'app nomme un projet.
const LANGUAGE: &str = "fr";

/// Le nom affiché : le titre en français, sinon le premier titre connu.
fn name(translations: &[api::ProjectTranslation]) -> String {
    translations
        .iter()
        .find(|translation| translation.language_code == LANGUAGE)
        .or_else(|| translations.first())
        .map(|translation| translation.title.clone())
        .unwrap_or_default()
}

/// « 6 à faire · 2 en cours », comme sur la carte d'un projet.
fn counts(todo: usize, doing: usize) -> String {
    match doing {
        0 => format!("{todo} à faire"),
        doing => format!("{todo} à faire · {doing} en cours"),
    }
}

fn info(detail: api::ProjectDetail, stacks: &[api::Stack]) -> ProjectInfo {
    let mut blocs = detail.blocs;
    blocs.sort_by_key(|bloc| bloc.position);
    ProjectInfo {
        texts: detail
            .translations
            .iter()
            .map(|translation| ProjectText {
                language: translation.language_code.clone(),
                title: translation.title.clone(),
                slug: translation.slug.clone(),
                meta_title: translation.meta_title.clone(),
                description: translation.meta_description.clone(),
            })
            .collect(),
        public: detail.is_public,
        github_url: detail.github_url.map(String::from),
        site_url: detail.prod_url.map(String::from),
        stacks: detail
            .stack_ids
            .iter()
            .filter_map(|id| stacks.iter().find(|stack| &stack.id.to_string() == id))
            .map(|stack| stack.title.clone())
            .collect(),
        started: detail.start_date,
        ended: detail.end_date,
        blocs: blocs
            .into_iter()
            .map(|bloc| ProjectBloc {
                title: bloc
                    .translations
                    .iter()
                    .find(|translation| translation.language_code == LANGUAGE)
                    .or_else(|| bloc.translations.first())
                    .map(|translation| translation.title.clone())
                    .unwrap_or_default(),
                kind: bloc.kind.as_str().to_owned(),
            })
            .collect(),
    }
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Projects)]
    pub struct Projects {
        #[property(get, builder(LoadState::default()))]
        pub state: Cell<LoadState>,
        pub session: OnceCell<Session>,
        pub list: OnceCell<gio::ListStore>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Projects {
        const NAME: &'static str = "OverkillProjects";
        type Type = super::Projects;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Projects {}
}

glib::wrapper! {
    /// La liste des projets. Les widgets lisent [`Projects::list`].
    pub struct Projects(ObjectSubclass<imp::Projects>);
}

impl Projects {
    pub fn new(session: &Session) -> Self {
        let projects: Self = glib::Object::new();
        let imp = projects.imp();
        imp.session.set(session.clone()).ok();
        imp.list.set(gio::ListStore::new::<Project>()).ok();
        projects
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("le service est créé avec la session")
    }

    /// Les projets, dans l'ordre choisi par le propriétaire.
    pub fn list(&self) -> &gio::ListStore {
        self.imp()
            .list
            .get()
            .expect("le service est créé avec sa liste")
    }

    pub fn find(&self, id: &str) -> Option<Project> {
        self.list()
            .iter::<Project>()
            .flatten()
            .find(|project| project.id() == id)
    }

    fn set_state(&self, state: LoadState) {
        if self.imp().state.replace(state) != state {
            self.notify_state();
        }
    }

    /// Vide la liste : la session est fermée.
    pub fn clear(&self) {
        self.list().remove_all();
        self.set_state(LoadState::Idle);
    }

    /// Lit les projets, puis le résumé de leurs tickets. Un projet déjà
    /// affiché garde son objet : seules ses propriétés changent.
    pub async fn load(&self) {
        if self.state() == LoadState::Loading {
            return;
        }
        if self.list().n_items() == 0 {
            self.set_state(LoadState::Loading);
        }
        let answer = self
            .session()
            .call(|client| async move { client.list_projects().await })
            .await;
        let Some(mut fetched) = heard(answer) else {
            self.set_state(LoadState::Failed);
            return;
        };
        fetched.sort_by_key(|project| project.position);

        let fresh: Vec<Project> = fetched
            .iter()
            .enumerate()
            .map(|(rank, project)| {
                let id = project.id.to_string();
                let name = name(&project.translations);
                let shown = self.find(&id).unwrap_or_else(|| Project::new(&id, "", ""));
                shown.set_name(name);
                shown.set_color(color_at(rank));
                shown
            })
            .collect();
        let list = self.list();
        let same_order = list.n_items() as usize == fresh.len()
            && list
                .iter::<Project>()
                .flatten()
                .zip(&fresh)
                .all(|(shown, fresh)| shown == *fresh);
        if !same_order {
            list.splice(0, list.n_items(), &fresh);
        }
        self.set_state(LoadState::Ready);

        self.load_counts(&fresh).await;
    }

    async fn load_counts(&self, projects: &[Project]) {
        let session = self.session();
        let statuses = session
            .call(|client| async move { client.list_statuses().await })
            .await;
        let Some(statuses) = heard(statuses) else {
            return;
        };
        for project in projects {
            let id = project.id();
            let tickets = session
                .call(move |client| {
                    let id = id.clone();
                    async move { client.list_tickets(&id, None).await }
                })
                .await;
            if let Some(tickets) = heard(tickets) {
                let arranged = arrange(&tickets, &statuses, &[]);
                project.set_counts(counts(arranged.todo.len(), arranged.doing.len()));
            }
        }
    }

    /// La fiche d'un projet. `None` si l'API ne répond pas.
    pub async fn info(&self, id: &str) -> Option<ProjectInfo> {
        let session = self.session();
        let id = id.to_owned();
        let detail = session
            .call(move |client| {
                let id = id.clone();
                async move { client.get_project(&id).await }
            })
            .await;
        let stacks = session
            .call(|client| async move { client.list_stacks().await })
            .await;
        Some(info(heard(detail)?, &heard(stacks)?))
    }

    /// Change la description d'un projet dans une langue. Vide, elle est
    /// retirée. L'API remplace la page entière : le reste est renvoyé tel quel.
    pub async fn set_description(&self, id: &str, text: &ProjectText, description: &str) -> bool {
        let description = Some(description.trim().to_owned()).filter(|text| !text.is_empty());
        let mut page = api::ProjectTranslationUpsert::new(text.slug.clone(), text.title.clone());
        page.meta_title = Some(text.meta_title.clone());
        page.meta_description = Some(description);
        let (id, language) = (id.to_owned(), text.language.clone());
        let answer = self
            .session()
            .call(move |client| {
                let (id, language, page) = (id.clone(), language.clone(), page.clone());
                async move {
                    client
                        .upsert_project_translation(&id, &language, page)
                        .await
                }
            })
            .await;
        heard(answer).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_skip_an_empty_in_progress_section() {
        assert_eq!(counts(6, 2), "6 à faire · 2 en cours");
        assert_eq!(counts(2, 0), "2 à faire");
    }
}
