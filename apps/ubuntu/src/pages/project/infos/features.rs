//! Les features du projet : leurs pastilles, et le panneau qui les cherche,
//! les crée, les modifie et les supprime. Ce sont les labels de ses tickets :
//! le service des tickets les tient.

use gtk::prelude::*;
use gtk::{gdk, glib};

use super::imp::{FAILURE, InfosTab, clear, tell};
use crate::models::Feature;
use crate::pages::attempt::refuse;
use crate::services::board::{Board, LoadState};
use crate::services::projects::SaveError;
use crate::ui;

const REQUIRED: &str = "Le nom est obligatoire";
const TAKEN: &str = "Ce nom existe déjà dans le projet";

/// « Aucun ticket », « 1 ticket », « 5 tickets ».
pub(super) fn count(tickets: usize) -> String {
    match tickets {
        0 => "Aucun ticket".to_owned(),
        1 => "1 ticket".to_owned(),
        several => format!("{several} tickets"),
    }
}

/// Ce que la suppression d'une feature retire à ses tickets.
pub(super) fn loss(tickets: usize) -> String {
    match tickets {
        0 => "Aucun ticket ne l'utilise.".to_owned(),
        1 => "1 ticket la perd, il n'est pas supprimé.".to_owned(),
        several => format!("{several} tickets la perdent, ils ne sont pas supprimés."),
    }
}

/// La feature qui porte déjà ce nom, à la casse près.
pub(super) fn named<'a>(features: &'a [Feature], name: &str) -> Option<&'a Feature> {
    let name = name.trim().to_lowercase();
    features
        .iter()
        .find(|feature| feature.name.to_lowercase() == name)
}

/// Les features dont le nom contient la recherche, et s'il faut proposer de
/// créer celle qui est cherchée : aucune ne porte déjà ce nom.
pub(super) fn matching<'a>(features: &'a [Feature], query: &str) -> (Vec<&'a Feature>, bool) {
    let query = query.trim().to_lowercase();
    let found = features
        .iter()
        .filter(|feature| feature.name.to_lowercase().contains(&query))
        .collect();
    (
        found,
        !query.is_empty() && named(features, &query).is_none(),
    )
}

/// Une pastille de couleur et un nom.
fn tagged(feature: &Feature) -> gtk::Box {
    let name = gtk::Label::builder()
        .label(&feature.name)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let content = gtk::Box::default();
    content.append(&ui::dot(&feature.color, 8));
    content.append(&name);
    content
}

impl InfosTab {
    pub(super) fn setup_features(&self, board: &Board) {
        self.board
            .set(board.clone())
            .expect("l'onglet n'est configuré qu'une fois");
        board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.fill_features()
        ));
        // Les tickets sont lus un peu avant que le service se dise prêt.
        board.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.fill_features()
        ));

        for (name, color) in Feature::COLORS {
            let swatch = gtk::Button::builder()
                .child(&ui::dot(color, 16))
                .tooltip_text(name)
                .accessible_role(gtk::AccessibleRole::Radio)
                .build();
            swatch.add_css_class("swatch");
            swatch.set_widget_name(color);
            swatch.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |swatch| imp.pick_color(&swatch.widget_name())
            ));
            self.feature_colors.append(&swatch);
        }

        // Le panneau s'ouvre sur la liste, ou sur la feature dont la
        // pastille a été cliquée.
        self.features_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let wanted = imp.feature_wanted.take();
                match wanted {
                    Some(id) => imp.edit_feature(&id),
                    None => imp.list_features(),
                }
            }
        ));
        self.feature_search.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                tell(&imp.feature_search_error, None);
                imp.fill_feature_rows();
            }
        ));
        // Entrée ouvre la feature qui porte ce nom, ou la crée.
        self.feature_search.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |search| {
                let known = named(&imp.project_features(), &search.text())
                    .map(|feature| feature.id.clone());
                match known {
                    Some(id) => imp.edit_feature(&id),
                    None => imp.create_feature(),
                }
            }
        ));
        self.feature_name.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| tell(&imp.feature_error, None)
        ));
        self.feature_name.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.save_feature()
        ));

        // Échap quitte la feature ouverte pour la liste. Sur la liste, il
        // ferme le panneau, comme partout.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                let listing = imp.feature_stack.visible_child_name().as_deref() == Some("list");
                if key == gdk::Key::Escape && !listing {
                    imp.list_features();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        self.feature_stack.add_controller(keys);
    }

    /// Les features du projet affiché, une fois ses tickets lus. Le service
    /// peut encore tenir celles d'un autre projet.
    fn known_features(&self) -> Option<Vec<Feature>> {
        let board = self.board.get()?;
        let shown = self.project.borrow();
        (board.state() == LoadState::Ready && board.project() == *shown && shown.is_some())
            .then(|| board.features())
    }

    fn project_features(&self) -> Vec<Feature> {
        self.known_features().unwrap_or_default()
    }

    /// La feature ouverte dans le panneau, telle que le projet la connaît.
    fn open_feature(&self) -> Option<Feature> {
        let edited = self.feature_edited.borrow();
        let (id, _) = edited.as_ref()?;
        self.project_features()
            .into_iter()
            .find(|feature| &feature.id == id)
    }

    /* ───────────── Section de la fiche ───────────── */

    /// Les pastilles des features, par ordre alphabétique. Le panneau
    /// ouvert suit.
    pub(super) fn fill_features(&self) {
        while let Some(chip) = self.features.first_child() {
            self.features.remove(&chip);
        }
        let known = self.known_features();
        self.features_button.set_sensitive(known.is_some());
        let Some(features) = known else {
            self.features_panel.popdown();
            return;
        };
        for feature in &features {
            let chip = gtk::Button::builder()
                .child(&tagged(feature))
                .action_name("infos.edit-feature")
                .action_target(&feature.id.to_variant())
                .tooltip_text(format!("Modifier {}", feature.name))
                .build();
            chip.add_css_class("feature-chip");
            self.features.append(&chip);
        }
        if features.is_empty() {
            let none = gtk::Label::new(Some("Aucune feature"));
            none.add_css_class("muted");
            none.add_css_class("t-caption");
            self.features.append(&none);
        }

        if self.feature_edited.borrow().is_none() {
            self.fill_feature_rows();
        } else if self.open_feature().is_none() {
            // La feature ouverte n'existe plus.
            self.list_features();
        }
    }

    /// Ouvre le panneau sur la liste : c'est là que mène « Gérer les
    /// features » d'un ticket.
    pub(super) fn manage_features(&self) {
        self.open_features(None);
    }

    /// Ouvre le panneau sur une feature : sa pastille a été cliquée.
    pub(super) fn show_feature(&self, id: &str) {
        self.open_features(Some(id));
    }

    /// Montre la liste ou une feature. Le panneau s'ouvre s'il est fermé et
    /// si son crayon est à l'écran.
    fn open_features(&self, wanted: Option<&str>) {
        if self.features_panel.is_visible() || !self.features_button.is_mapped() {
            match wanted {
                Some(id) => self.edit_feature(id),
                None => self.list_features(),
            }
        } else {
            self.feature_wanted.replace(wanted.map(str::to_owned));
            self.features_button.popup();
        }
    }

    /* ───────────── Liste du panneau ───────────── */

    pub(super) fn list_features(&self) {
        self.feature_edited.replace(None);
        self.feature_stack.set_visible_child_name("list");
        self.feature_search.set_text("");
        tell(&self.feature_search_error, None);
        self.fill_feature_rows();
        self.feature_search.grab_focus();
    }

    /// Les features trouvées, avec le nombre de leurs tickets non archivés,
    /// puis la ligne qui crée celle qui est cherchée.
    pub(super) fn fill_feature_rows(&self) {
        clear(&self.feature_rows);
        let Some(board) = self.board.get() else {
            return;
        };
        let features = self.project_features();
        let query = self.feature_search.text();
        let (found, create) = matching(&features, &query);
        for feature in found {
            let content = tagged(feature);
            if let Some(name) = content.last_child() {
                name.set_hexpand(true);
            }
            let (current, _) = board.feature_use(&feature.id);
            let tickets = gtk::Label::new(Some(&count(current)));
            tickets.add_css_class("count");
            content.append(&tickets);
            content.append(&gtk::Image::from_icon_name("ph-pencil-simple-symbolic"));
            let row = gtk::Button::builder()
                .child(&content)
                .action_name("infos.edit-feature")
                .action_target(&feature.id.to_variant())
                .tooltip_text(format!("Modifier {}", feature.name))
                .build();
            row.add_css_class("menu-row");
            self.feature_rows.append(&row);
        }
        if create {
            let content = gtk::Box::default();
            content.append(&ui::dot(Feature::free_color(&features), 8));
            content.append(&gtk::Label::new(Some(&format!(
                "Créer « {} »",
                query.trim()
            ))));
            let row = gtk::Button::builder().child(&content).build();
            row.add_css_class("menu-row");
            row.add_css_class("create");
            row.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.create_feature()
            ));
            self.feature_rows.append(&row);
        }
        if self.feature_rows.first_child().is_none() {
            let none = gtk::Label::builder()
                .label("Aucune feature")
                .xalign(0.0)
                .build();
            none.add_css_class("muted");
            none.add_css_class("none");
            self.feature_rows.append(&none);
        }
    }

    /// Crée la feature cherchée. Un refus s'affiche sous le champ, qui
    /// garde la saisie.
    pub(super) fn create_feature(&self) {
        let Some(board) = self.board.get().cloned() else {
            return;
        };
        let name = self.feature_search.text().trim().to_owned();
        if name.is_empty() || self.known_features().is_none() {
            return;
        }
        self.feature_search.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let created = board.create_feature(&name).await;
                imp.feature_search.set_sensitive(true);
                match created {
                    Ok(_) => {
                        imp.feature_search.set_text("");
                        imp.fill_feature_rows();
                    }
                    Err(SaveError::Taken) => tell(&imp.feature_search_error, Some(TAKEN)),
                    Err(_) => tell(&imp.feature_search_error, Some(FAILURE)),
                }
                imp.feature_search.grab_focus();
            }
        ));
    }

    /* ───────────── Une feature ouverte ───────────── */

    /// Montre le nom et la couleur d'une feature, prêts à être changés.
    pub(super) fn edit_feature(&self, id: &str) {
        let known = self
            .project_features()
            .into_iter()
            .find(|feature| feature.id == id);
        let Some(feature) = known else {
            self.list_features();
            return;
        };
        self.feature_edited
            .replace(Some((feature.id, feature.color)));
        self.feature_name.set_text(&feature.name);
        tell(&self.feature_error, None);
        self.show_color();
        self.feature_stack.set_visible_child_name("form");
        self.feature_name.grab_focus();
    }

    fn pick_color(&self, color: &str) {
        if let Some((_, chosen)) = self.feature_edited.borrow_mut().as_mut() {
            *chosen = color.to_owned();
        }
        self.show_color();
    }

    /// Entoure la teinte choisie. Une couleur venue d'ailleurs n'en entoure
    /// aucune : la feature la garde tant qu'une teinte n'est pas choisie.
    fn show_color(&self) {
        let chosen = self
            .feature_edited
            .borrow()
            .as_ref()
            .map(|(_, color)| color.clone());
        let mut swatch = self.feature_colors.first_child();
        while let Some(current) = swatch {
            let on = chosen
                .as_deref()
                .is_some_and(|color| color.eq_ignore_ascii_case(&current.widget_name()));
            if on {
                current.add_css_class("chosen");
            } else {
                current.remove_css_class("chosen");
            }
            current.update_state(&[gtk::accessible::State::Checked(if on {
                gtk::AccessibleTristate::True
            } else {
                gtk::AccessibleTristate::False
            })]);
            swatch = current.next_sibling();
        }
    }

    /// Enregistre le nom et la couleur, puis revient à la liste. Un refus
    /// s'affiche sous le champ, qui garde la saisie.
    pub(super) fn save_feature(&self) {
        let (Some(board), Some((id, color))) = (
            self.board.get().cloned(),
            self.feature_edited.borrow().clone(),
        ) else {
            return;
        };
        let name = self.feature_name.text().trim().to_owned();
        if name.is_empty() {
            tell(&self.feature_error, Some(REQUIRED));
            return;
        }
        let taken = named(&self.project_features(), &name).is_some_and(|feature| feature.id != id);
        if taken {
            tell(&self.feature_error, Some(TAKEN));
            return;
        }
        self.feature_form.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let saved = board.update_feature(&id, &name, &color).await;
                imp.feature_form.set_sensitive(true);
                let still = imp
                    .feature_edited
                    .borrow()
                    .as_ref()
                    .is_some_and(|(edited, _)| edited == &id);
                if !still {
                    return;
                }
                match saved {
                    Ok(()) => imp.list_features(),
                    Err(refusal) => {
                        let reason = if refusal == SaveError::Taken {
                            TAKEN
                        } else {
                            FAILURE
                        };
                        tell(&imp.feature_error, Some(reason));
                        imp.feature_name.grab_focus();
                    }
                }
            }
        ));
    }

    /// Revient de la confirmation au nom et à la couleur.
    pub(super) fn keep_feature(&self) {
        self.feature_stack.set_visible_child_name("form");
        self.feature_name.grab_focus();
    }

    /// Demande confirmation dans le panneau, avec le nombre de tickets qui
    /// perdent la feature, archivés compris.
    pub(super) fn ask_delete_feature(&self) {
        let (Some(board), Some(feature)) = (self.board.get(), self.open_feature()) else {
            return;
        };
        let (_, all) = board.feature_use(&feature.id);
        self.delete_title
            .set_label(&format!("Supprimer « {} » ?", feature.name));
        self.delete_text.set_label(&loss(all));
        self.feature_stack.set_visible_child_name("delete");
        self.keep_feature.grab_focus();
    }

    pub(super) fn delete_feature(&self) {
        let (Some(board), Some((id, _))) = (
            self.board.get().cloned(),
            self.feature_edited.borrow().clone(),
        ) else {
            return;
        };
        self.feature_stack.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let deleted = board.delete_feature(&id).await;
                imp.feature_stack.set_sensitive(true);
                if deleted {
                    imp.list_features();
                } else {
                    let again = glib::clone!(
                        #[weak]
                        imp,
                        move || imp.delete_feature()
                    );
                    refuse(
                        &board.link(),
                        &imp.toast,
                        "La feature n'a pas été supprimée",
                        again,
                    );
                }
            }
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gtk::subclass::prelude::*;
    use serde_json::{Value, json};
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::models::Project;
    use crate::services::board::tests::{KANBAN, PROJECT, SERVER, mount_project};
    use crate::services::projects::Projects;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    fn feature(name: &str) -> Feature {
        Feature {
            id: name.to_lowercase(),
            name: name.to_owned(),
            color: "#5A78C8".to_owned(),
        }
    }

    #[test]
    fn tickets_are_counted_in_words() {
        assert_eq!(count(0), "Aucun ticket");
        assert_eq!(count(1), "1 ticket");
        assert_eq!(count(5), "5 tickets");
        assert_eq!(loss(0), "Aucun ticket ne l'utilise.");
        assert_eq!(loss(1), "1 ticket la perd, il n'est pas supprimé.");
        assert_eq!(loss(3), "3 tickets la perdent, ils ne sont pas supprimés.");
    }

    #[test]
    fn the_search_finds_features_and_offers_to_create_a_new_name() {
        let features = [feature("Kanban"), feature("Serveur"), feature("Interface")];
        let found = |query: &str| {
            let (found, create) = matching(&features, query);
            let names: Vec<&str> = found.iter().map(|feature| feature.name.as_str()).collect();
            (names, create)
        };
        assert_eq!(found(""), (vec!["Kanban", "Serveur", "Interface"], false));
        assert_eq!(found(" er "), (vec!["Serveur", "Interface"], true));
        // Un nom déjà pris, à la casse près, ne se crée pas.
        assert_eq!(found("KANBAN"), (vec!["Kanban"], false));
        assert_eq!(found("Diagrammes"), (vec![], true));
        assert_eq!(
            named(&features, " serveur ").map(|feature| feature.id.as_str()),
            Some("serveur")
        );
        assert!(named(&features, "serv").is_none());
    }

    /// Un faux serveur avec le projet des tests de tickets, qui répond
    /// `status` aux écritures sur ses features.
    async fn feature_server(status: u16) -> MockServer {
        let api = server().await;
        mount_project(&api).await;
        let label = json!({
            "id": "00000000-0000-4000-8000-0000000000a3",
            "projectId": PROJECT,
            "slug": "diagrammes",
            "name": "Diagrammes",
            "color": "#8C6FE0",
        });
        let refusal = json!({ "error": { "code": "conflict", "message": "Slug déjà pris" } });
        for (verb, route, accepted) in [
            ("POST", "^/v1/projects/[^/]+/labels$", 201),
            ("PATCH", "^/v1/labels/[^/]+$", 200),
            ("DELETE", "^/v1/labels/[^/]+$", 204),
        ] {
            let answer = match (status, accepted) {
                (200, 204) => ResponseTemplate::new(204),
                (200, accepted) => ResponseTemplate::new(accepted).set_body_json(label.clone()),
                (refused, _) => ResponseTemplate::new(refused).set_body_json(refusal.clone()),
            };
            Mock::given(method(verb))
                .and(path_regex(route))
                .respond_with(answer)
                .mount(&api)
                .await;
        }
        api
    }

    async fn until(done: impl Fn() -> bool) {
        for _ in 0..200 {
            if done() {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    /// L'onglet du projet, ses tickets et ses features lus.
    async fn tab(api: &MockServer) -> super::super::InfosTab {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let board = Board::new(&session);
        let tab: super::super::InfosTab = glib::Object::new();
        tab.setup(&Projects::new(&session), &board);
        tab.show(&Project::new(PROJECT, "Overkill", "blue"));
        board.open(PROJECT).await;
        tab
    }

    /// Ce que l'app a envoyé avec ce verbe : le chemin, puis le corps.
    async fn sent(api: &MockServer, verb: &str) -> Vec<(String, Value)> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == verb)
            .filter(|request| !request.url.path().starts_with("/v1/auth"))
            .map(|request| {
                let path = request.url.path().trim_start_matches("/v1").to_owned();
                (path, request.body_json().unwrap_or(Value::Null))
            })
            .collect()
    }

    fn act(tab: &super::super::InfosTab, action: &str) {
        WidgetExt::activate_action(tab, action, None).expect("l'action existe");
    }

    /// Les textes d'un widget et de ce qu'il contient, dans l'ordre.
    fn texts(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = widget.as_ref().first_child();
        while let Some(current) = child {
            match current.downcast_ref::<gtk::Label>() {
                Some(label) => found.push(label.label().to_string()),
                None => found.extend(texts(&current)),
            }
            child = current.next_sibling();
        }
        found
    }

    fn page(tab: &super::super::InfosTab) -> Option<glib::GString> {
        tab.imp().feature_stack.visible_child_name()
    }

    fn chosen_colors(tab: &super::super::InfosTab) -> Vec<glib::GString> {
        let mut chosen = Vec::new();
        let mut swatch = tab.imp().feature_colors.first_child();
        while let Some(current) = swatch {
            if current.has_css_class("chosen") {
                chosen.push(current.widget_name());
            }
            swatch = current.next_sibling();
        }
        chosen
    }

    #[gtk::test]
    fn the_sheet_lists_the_features_and_the_panel_counts_their_tickets() {
        let api = prepare(feature_server(200));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(texts(&*imp.features), ["Kanban", "Serveur"]);
            assert!(imp.features_button.is_sensitive());

            imp.list_features();
            assert_eq!(
                texts(&*imp.feature_rows),
                ["Kanban", "1 ticket", "Serveur", "Aucun ticket"]
            );

            // Un nom absent de la liste se crée ; un nom pris, non.
            imp.feature_search.set_text("ser");
            assert_eq!(
                texts(&*imp.feature_rows),
                ["Serveur", "Aucun ticket", "Créer « ser »"]
            );
            imp.feature_search.set_text("diag");
            assert_eq!(texts(&*imp.feature_rows), ["Créer « diag »"]);

            // Entrée sur un nom déjà pris ouvre cette feature.
            imp.feature_search.set_text("SERVEUR");
            assert_eq!(texts(&*imp.feature_rows), ["Serveur", "Aucun ticket"]);
            imp.feature_search.emit_activate();
            assert_eq!(page(&tab).as_deref(), Some("form"));
            assert_eq!(imp.feature_name.text(), "Serveur");
            // Sa couleur n'est pas une des huit teintes : aucune n'est entourée.
            assert!(chosen_colors(&tab).is_empty());
            assert!(sent(&api, "POST").await.is_empty());

            // Un autre projet : ses features ne sont pas encore lues.
            tab.show(&Project::new(
                "00000000-0000-4000-8000-000000000999",
                "Autre",
                "teal",
            ));
            assert!(texts(&*imp.features).is_empty());
            assert!(!imp.features_button.is_sensitive());
        });
    }

    #[gtk::test]
    fn a_searched_name_creates_a_feature() {
        let api = prepare(feature_server(200));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            imp.list_features();
            imp.feature_search.set_text(" Diagrammes ");
            imp.feature_search.emit_activate();
            until(|| imp.feature_search.is_sensitive()).await;

            assert_eq!(
                sent(&api, "POST").await,
                [(
                    format!("/projects/{PROJECT}/labels"),
                    json!({ "name": "Diagrammes", "slug": "diagrammes", "color": "#8C6FE0" })
                )]
            );
            // La liste revient entière, prête pour une autre recherche.
            assert_eq!(imp.feature_search.text(), "");
            assert!(!imp.feature_search_error.get_visible());
            assert_eq!(page(&tab).as_deref(), Some("list"));
        });
    }

    #[gtk::test]
    fn a_refused_name_is_told_under_the_field_which_keeps_it() {
        let api = prepare(feature_server(409));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // À la création : un autre nom qui donne la même adresse.
            imp.list_features();
            imp.feature_search.set_text("Kanban !");
            imp.feature_search.emit_activate();
            until(|| imp.feature_search_error.get_visible()).await;
            assert_eq!(imp.feature_search_error.label(), TAKEN);
            assert_eq!(imp.feature_search.text(), "Kanban !");
            // Reprendre la saisie retire l'erreur.
            imp.feature_search.set_text("Kanban 2");
            assert!(!imp.feature_search_error.get_visible());

            // Au renommage, le nom d'une autre feature n'est pas envoyé.
            imp.edit_feature(KANBAN);
            imp.feature_name.set_text(" serveur ");
            act(&tab, "infos.save-feature");
            assert_eq!(imp.feature_error.label(), TAKEN);
            assert!(imp.feature_error.get_visible());
            imp.feature_name.set_text("  ");
            imp.feature_name.emit_activate();
            assert_eq!(imp.feature_error.label(), REQUIRED);
            assert!(sent(&api, "PATCH").await.is_empty());

            // Refusé par l'API, il reste dans le champ avec son erreur.
            imp.feature_name.set_text("Serveur !");
            assert!(!imp.feature_error.get_visible());
            act(&tab, "infos.save-feature");
            until(|| imp.feature_error.get_visible()).await;
            assert_eq!(imp.feature_error.label(), TAKEN);
            assert_eq!(imp.feature_name.text(), "Serveur !");
            assert_eq!(page(&tab).as_deref(), Some("form"));
        });
    }

    #[gtk::test]
    fn a_feature_is_renamed_recoloured_and_deleted() {
        let api = prepare(feature_server(200));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // La pastille de la fiche ouvre sa feature.
            WidgetExt::activate_action(&tab, "infos.edit-feature", Some(&KANBAN.to_variant()))
                .expect("l'action existe");
            assert_eq!(page(&tab).as_deref(), Some("form"));
            assert_eq!(imp.feature_name.text(), "Kanban");
            assert_eq!(chosen_colors(&tab), ["#5A78C8"]);

            // Le nom et la couleur partent ensemble, avec l'adresse du nom.
            imp.feature_name.set_text(" Tableau de bord ");
            let teal = imp
                .feature_colors
                .last_child()
                .and_then(|grey| grey.prev_sibling())
                .and_downcast::<gtk::Button>()
                .expect("la septième teinte");
            assert_eq!(teal.tooltip_text().as_deref(), Some("Sarcelle"));
            teal.emit_clicked();
            assert_eq!(chosen_colors(&tab), ["#3FA886"]);
            act(&tab, "infos.save-feature");
            until(|| page(&tab).as_deref() == Some("list")).await;
            assert_eq!(
                sent(&api, "PATCH").await,
                [(
                    format!("/labels/{KANBAN}"),
                    json!({ "name": "Tableau de bord", "slug": "tableau-de-bord", "color": "#3FA886" })
                )]
            );

            // La suppression se confirme dans le panneau, tickets comptés.
            imp.edit_feature(KANBAN);
            act(&tab, "infos.ask-delete-feature");
            assert_eq!(page(&tab).as_deref(), Some("delete"));
            assert_eq!(imp.delete_title.label(), "Supprimer « Kanban » ?");
            assert_eq!(
                imp.delete_text.label(),
                "1 ticket la perd, il n'est pas supprimé."
            );
            // « Garder » revient à la feature.
            act(&tab, "infos.keep-feature");
            assert_eq!(page(&tab).as_deref(), Some("form"));
            assert!(sent(&api, "DELETE").await.is_empty());

            imp.edit_feature(SERVER);
            act(&tab, "infos.ask-delete-feature");
            assert_eq!(imp.delete_text.label(), "Aucun ticket ne l'utilise.");
            act(&tab, "infos.delete-feature");
            until(|| page(&tab).as_deref() == Some("list")).await;
            assert_eq!(
                sent(&api, "DELETE").await,
                [(format!("/labels/{SERVER}"), Value::Null)]
            );
        });
    }
}
