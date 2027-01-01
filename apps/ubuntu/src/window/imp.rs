use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, gio, glib, graphene};

use crate::application::Application;
use crate::navigation::Route;
use crate::pages::home::HomePage;
use crate::pages::onboarding::Onboarding;
use crate::pages::project::ProjectPage;
use crate::pages::projects::{NewProjectDialog, ProjectsPage};
use crate::services::board::{Board, Place};
use crate::services::devices::Devices;
use crate::services::link::Link;
use crate::services::projects::Projects;
use crate::services::session::{Session, SessionState};
use crate::shell::account;
use crate::shell::header::Header;
use crate::shell::lost;
use crate::shell::palette::{Command, Palette, Recent, Recents};
use crate::shell::settings::{SECTIONS, SettingsDialog};
use crate::shell::sidebar::Sidebar;
use crate::tokens;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/window.ui")]
pub struct Window {
    #[template_child]
    root: TemplateChild<gtk::Stack>,
    #[template_child]
    onboarding: TemplateChild<Onboarding>,
    #[template_child]
    sidebar: TemplateChild<Sidebar>,
    #[template_child]
    header: TemplateChild<Header>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    palette: TemplateChild<Palette>,
    #[template_child]
    theme_veil: TemplateChild<gtk::Picture>,
    theme_fade: OnceCell<adw::TimedAnimation>,

    settings: OnceCell<gio::Settings>,
    projects: OnceCell<Projects>,
    /// La page partagée par tous les projets.
    project_page: OnceCell<ProjectPage>,
    /// Les appareils connectés : la fenêtre Paramètres et le menu du compte
    /// lisent la même liste.
    devices: OnceCell<Devices>,
    /// La fenêtre Paramètres, tant qu'elle est ouverte.
    settings_dialog: glib::WeakRef<SettingsDialog>,
    /// La fenêtre « Connexion perdue », tant qu'elle est ouverte.
    lost: RefCell<Option<adw::Dialog>>,
    new_ticket: OnceCell<gio::SimpleAction>,
    /// Les derniers tickets et projets ouverts : la palette les propose.
    recents: OnceCell<Recents>,
}

#[glib::object_subclass]
impl ObjectSubclass for Window {
    const NAME: &'static str = "OverkillWindow";
    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        // Les widgets cités par le gabarit doivent être enregistrés avant lui.
        Onboarding::ensure_type();
        Sidebar::ensure_type();
        Header::ensure_type();
        Palette::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Window {}
impl WidgetImpl for Window {}

impl WindowImpl for Window {
    fn close_request(&self) -> glib::Propagation {
        self.save_size();
        self.parent_close_request()
    }
}

impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}

impl Window {
    /// Branche la fenêtre sur les préférences, la session, les données et la
    /// navigation. Appelé une fois, juste après la création.
    pub(super) fn setup(&self, app: &Application) {
        let obj = self.obj();
        let settings = app.settings();
        self.settings
            .set(settings.clone())
            .expect("la fenêtre n'est configurée qu'une fois");

        obj.set_default_size(settings.int("window-width"), settings.int("window-height"));
        if settings.boolean("window-maximized") {
            obj.maximize();
        }

        // L'app ne se montre qu'une fois la session ouverte.
        self.onboarding.setup(app.session(), settings);
        self.onboarding.connect_done_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_root(true)
        ));
        self.show_root(false);

        let session = app.session();
        let projects = Projects::new(session);
        // Une capture de développement n'écrit pas dans les préférences.
        #[cfg(debug_assertions)]
        let recents = if crate::dev::wants_own_instance() {
            Recents::in_memory()
        } else {
            Recents::new(settings)
        };
        #[cfg(not(debug_assertions))]
        let recents = Recents::new(settings);
        self.palette.setup(&projects, &recents);
        if self.recents.set(recents).is_err() {
            unreachable!("la fenêtre n'est configurée qu'une fois");
        }
        self.add_pages(&projects, &Board::new(session));
        let devices = Devices::new(session);
        self.sidebar.bind_account(session.link(), &devices);
        self.devices
            .set(devices)
            .expect("la fenêtre n'est configurée qu'une fois");
        // Le nom du compte sous la barre latérale, et son adresse dans son menu.
        let follow_account = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |session: &Session| {
                let (name, email) = (session.name(), session.email());
                imp.sidebar
                    .set_account_name(account::shown_name(name.as_deref(), email.as_deref()));
                imp.sidebar.set_account_email(email.unwrap_or_default());
            }
        );
        follow_account(session);
        session.connect_email_notify(follow_account.clone());
        session.connect_name_notify(follow_account);
        let open_settings = self.add_settings_action(session);
        self.follow_link(session);
        // Le fil d'Ariane ne propose que les projets en cours.
        self.header.bind_projects(projects.active());

        // Les projets sont lus dès que la session est ouverte, et oubliés
        // quand elle se ferme.
        let follow_session = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            projects,
            move |session: &Session| {
                let signed_in = session.state() == SessionState::SignedIn;
                open_settings.set_enabled(signed_in);
                if signed_in {
                    glib::spawn_future_local(async move { projects.load().await });
                } else {
                    projects.clear();
                    imp.palette.close();
                    // Les dernières ouvertures sont celles du compte.
                    if let Some(recents) = imp.recents.get()
                        && session.state() == SessionState::SignedOut
                    {
                        recents.clear();
                    }
                    if let Some(page) = imp.project_page.get() {
                        page.forget();
                    }
                    if let Some(devices) = imp.devices.get() {
                        devices.forget();
                    }
                    if let Some(dialog) = imp.settings_dialog.upgrade() {
                        dialog.close();
                    }
                }
            }
        );
        follow_session(session);
        session.connect_state_notify(follow_session);
        if self.projects.set(projects).is_err() {
            unreachable!("la fenêtre n'est configurée qu'une fois");
        }

        // Le bouton primaire de l'en-tête : un ticket, dans l'onglet Tickets
        // d'un projet seulement.
        let new_ticket = gio::SimpleAction::new("new-ticket", None);
        new_ticket.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _| {
                if let Some(page) = imp.project_page.get() {
                    page.start_new_ticket();
                }
            }
        ));
        obj.add_action(&new_ticket);
        self.new_ticket
            .set(new_ticket)
            .expect("la fenêtre n'est configurée qu'une fois");

        // « + Projet », dans l'en-tête de la liste, et « Créer un projet »
        // quand il n'y en a aucun.
        let new_project = gio::SimpleAction::new("new-project", None);
        new_project.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _| imp.start_new_project()
        ));
        obj.add_action(&new_project);

        // La préférence pilote la propriété de la barre latérale et s'expose
        // en action `win.sidebar-collapsed`.
        settings
            .bind("sidebar-collapsed", &*self.sidebar, "collapsed")
            .build();
        obj.add_action(&settings.create_action("sidebar-collapsed"));

        let navigate = gio::SimpleAction::new_stateful(
            "navigate",
            Some(glib::VariantTy::STRING),
            &Route::DEFAULT.path().to_variant(),
        );
        navigate.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |action, target| {
                let Some(route) = target.and_then(|t| t.str()).and_then(Route::parse) else {
                    return;
                };
                if imp.show(&route) {
                    action.set_state(&route.path().to_variant());
                    if let Route::Project(id) = &route {
                        imp.record(Recent::Project(id.clone()));
                    }
                }
            }
        ));
        obj.add_action(&navigate);

        // Un ticket choisi hors de son projet : la cible est
        // `<projet>/<ticket>`. Le projet s'ouvre sur ce ticket.
        let open_ticket = gio::SimpleAction::new("open-ticket", Some(glib::VariantTy::STRING));
        open_ticket.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            navigate,
            move |_, target| {
                let Some((project, ticket)) =
                    target.and_then(|t| t.str()).and_then(|t| t.split_once('/'))
                else {
                    return;
                };
                let route = Route::Project(project.to_owned());
                if !imp.show(&route) {
                    return;
                }
                navigate.set_state(&route.path().to_variant());
                imp.show_ticket(project, ticket);
            }
        ));
        obj.add_action(&open_ticket);
        self.add_palette_actions();
        self.add_key_shortcuts();
        self.show(&Route::DEFAULT);
    }

    /// Montre un ticket du projet qui vient de s'ouvrir, là où son état le
    /// range : le détail d'un ticket ouvert, la frise pour un ticket terminé,
    /// « Terminés et archivés » pour un ticket archivé. Un sous-ticket suit
    /// le ticket de premier niveau qui le porte.
    fn show_ticket(&self, project: &str, ticket: &str) {
        let Some(page) = self.project_page.get() else {
            return;
        };
        self.record(Recent::Ticket {
            project: project.to_owned(),
            ticket: ticket.to_owned(),
        });
        let tickets = self.projects.get().and_then(|all| all.tickets_of(project));
        let Some(found) = tickets.as_deref().and_then(|all| all.locate(ticket)) else {
            // Pas encore lu, ou tout juste créé : l'onglet le cherchera.
            page.want_ticket(ticket);
            return;
        };
        let sub = found.parent.is_some();
        match found.place {
            Place::Doing | Place::Todo => page.want_ticket(ticket),
            // Le panneau de la frise n'ouvre qu'un ticket terminé : pour un
            // sous-ticket encore ouvert, celui qui le porte.
            Place::Done => page.show_finished(
                &found.card.name,
                found.card.ended,
                sub.then_some(found.card.id.as_str()),
                if found.ticket.is_done() {
                    ticket
                } else {
                    found.card.id.as_str()
                },
            ),
            Place::Archived => page.show_archived(&found.card.name),
        }
    }

    /// Note une ouverture pour « Ouverts récemment ».
    fn record(&self, opening: Recent) {
        if let Some(recents) = self.recents.get() {
            recents.record(opening);
        }
    }

    /// Le projet en cours affiché : celui où la palette crée un ticket.
    fn open_project(&self) -> Option<String> {
        if self.stack.visible_child_name().as_deref() != Some("project") {
            return None;
        }
        let state = self.obj().action_state("navigate")?;
        let Some(Route::Project(id)) = state.str().and_then(Route::parse) else {
            return None;
        };
        let project = self.projects.get()?.find(&id)?;
        (!project.finished(crate::dates::today())).then_some(id)
    }

    /// `win.open-palette` ouvre la palette Ctrl K, ou la ferme si elle est
    /// ouverte. Elle ne s'ouvre pas par-dessus une fenêtre, ni avant la
    /// connexion.
    fn add_palette_actions(&self) {
        let obj = self.obj();
        let open = gio::SimpleAction::new("open-palette", None);
        open.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _| {
                if imp.palette.is_open() {
                    imp.palette.close();
                } else {
                    imp.open_palette("");
                }
            }
        ));
        obj.add_action(&open);

        // La palette ouverte sur une saisie, pour une capture d'écran.
        #[cfg(debug_assertions)]
        {
            let search = gio::SimpleAction::new("search", Some(glib::VariantTy::STRING));
            search.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, text| imp.open_palette(text.and_then(|text| text.str()).unwrap_or(""))
            ));
            obj.add_action(&search);
        }

        self.palette.connect_run(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |command| imp.run(command)
        ));
    }

    fn open_palette(&self, text: &str) {
        if self.obj().visible_dialog().is_some() || !self.onboarding.done() {
            return;
        }
        self.palette.open(self.open_project().as_deref(), text);
    }

    /// Fait ce que le résultat choisi dans la palette demande.
    fn run(&self, command: Command) {
        let obj = self.obj();
        let act = |name: &str, target: Option<&str>| {
            let target = target.map(|target| target.to_variant());
            WidgetExt::activate_action(&*obj, name, target.as_ref()).ok();
        };
        match command {
            Command::OpenTicket { project, ticket } => {
                act("win.open-ticket", Some(&format!("{project}/{ticket}")));
            }
            Command::OpenProject(id) => {
                act("win.navigate", Some(&Route::Project(id).path()));
            }
            Command::GoHome => act("win.navigate", Some(&Route::Home.path())),
            Command::GoProjects => act("win.navigate", Some(&Route::Projects.path())),
            Command::NewProject => act("win.new-project", None),
            Command::NewTicket => {
                if let Some(page) = self.project_page.get() {
                    page.start_new_ticket();
                }
            }
            Command::CreateTicket { project, title } => {
                // Le projet affiché à l'ouverture de la palette l'est encore.
                if self.open_project().as_deref() == Some(project.as_str())
                    && let Some(page) = self.project_page.get()
                {
                    page.create_ticket(&title);
                }
            }
            Command::SwitchTheme { dark } => {
                act(
                    "app.color-scheme",
                    Some(if dark { "nuit" } else { "clair" }),
                );
            }
        }
    }

    /// `win.open-settings` ouvre la fenêtre Paramètres sur une rubrique. Si
    /// elle est déjà ouverte, elle change de rubrique. La page en cours reste
    /// derrière, et son entrée reste surlignée dans la barre latérale.
    fn add_settings_action(&self, session: &Session) -> gio::SimpleAction {
        let open = gio::SimpleAction::new("open-settings", Some(glib::VariantTy::STRING));
        open.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            session,
            move |_, target| {
                let section = target.and_then(|t| t.str()).unwrap_or(SECTIONS[0]);
                if let Some(dialog) = imp.settings_dialog.upgrade() {
                    dialog.set_section(section);
                    return;
                }
                let Some(devices) = imp.devices.get() else {
                    return;
                };
                let dialog = SettingsDialog::new(&session, devices, section);
                imp.settings_dialog.set(Some(&dialog));
                dialog.present(Some(&*imp.obj()));
            }
        ));
        self.obj().add_action(&open);
        open
    }

    /// Les raccourcis d'une seule touche. Ils sont lus après le widget qui a
    /// le focus : une lettre tapée dans un champ reste dans le champ.
    fn add_key_shortcuts(&self) {
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, modifiers| {
                let held = gdk::ModifierType::CONTROL_MASK
                    | gdk::ModifierType::ALT_MASK
                    | gdk::ModifierType::SUPER_MASK;
                if modifiers.intersects(held) || !imp.takes_key_shortcuts() {
                    return glib::Propagation::Proceed;
                }
                match key {
                    // « N » : un ticket, là où « + Ticket » en crée un.
                    gdk::Key::n | gdk::Key::N => {
                        match imp.new_ticket.get().filter(|action| action.is_enabled()) {
                            Some(new_ticket) => {
                                new_ticket.activate(None);
                                glib::Propagation::Stop
                            }
                            None => glib::Propagation::Proceed,
                        }
                    }
                    _ => glib::Propagation::Proceed,
                }
            }
        ));
        self.obj().add_controller(keys);
    }

    /// Faux tant qu'une fenêtre ou un menu est ouvert par-dessus la page :
    /// une touche ne doit rien lancer derrière.
    fn takes_key_shortcuts(&self) -> bool {
        let obj = self.obj();
        if obj.visible_dialog().is_some() || !self.onboarding.done() || self.palette.is_open() {
            return false;
        }
        let mut focused = gtk::prelude::RootExt::focus(&*obj);
        while let Some(widget) = focused {
            if widget.is::<gtk::Popover>() {
                return false;
            }
            focused = widget.parent();
        }
        true
    }

    /// L'état du serveur s'écrit sous le nom du compte. Pendant une coupure,
    /// « Réessayer » (`win.retry-link`) lui demande s'il répond de nouveau,
    /// et à son retour les pages relisent ce qu'elles montrent.
    fn follow_link(&self, session: &Session) {
        let link = session.link();
        for (source, target) in [
            ("state", "link-state"),
            ("offline", "offline"),
            ("retrying", "retrying"),
        ] {
            link.bind_property(source, &*self.sidebar, target)
                .sync_create()
                .build();
        }

        let retry = gio::SimpleAction::new("retry-link", None);
        retry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            session,
            move |_, _| {
                glib::spawn_future_local(async move {
                    // Le retour du serveur fait tout relire (`restored`).
                    // S'il n'était pas coupé mais en panne, rien ne le
                    // signale : la relecture se demande ici.
                    let cut = session.link().offline();
                    if session.retry().await && !cut {
                        imp.reread();
                    }
                });
            }
        ));
        self.obj().add_action(&retry);

        // Une relecture échoue alors que la page a des données : la fenêtre
        // « Connexion perdue » le dit, une fois par coupure.
        link.connect_lost(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            link,
            move || imp.tell_lost(&link)
        ));
        link.connect_restored(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || {
                // Le serveur répond : la fenêtre se ferme et tout est relu.
                if let Some(lost) = imp.lost.take() {
                    lost.close();
                }
                imp.reread();
            }
        ));
    }

    fn tell_lost(&self, link: &Link) {
        if self.lost.borrow().is_some() {
            return;
        }
        let lost = lost::dialog(link);
        lost.connect_closed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                imp.lost.replace(None);
            }
        ));
        lost.present(Some(&*self.obj()));
        self.lost.replace(Some(lost));
    }

    /// Relit les projets et le projet ouvert : le serveur répond de nouveau.
    fn reread(&self) {
        if let Some(projects) = self.projects.get().cloned() {
            glib::spawn_future_local(async move { projects.load().await });
        }
        if let Some(page) = self.project_page.get() {
            page.reread();
        }
    }

    /// Une page par route.
    fn add_pages(&self, projects: &Projects, board: &Board) {
        self.stack
            .add_named(&HomePage::new(projects), Some(Route::Home.page()));
        self.stack
            .add_named(&ProjectsPage::new(projects), Some(Route::Projects.page()));

        let project_page = ProjectPage::new(projects, board);
        project_page.connect_tab_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.update_new_button()
        ));
        project_page.connect_ticket_opened(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |project, ticket| {
                imp.record(Recent::Ticket {
                    project: project.to_owned(),
                    ticket: ticket.to_owned(),
                });
            }
        ));
        self.stack.add_named(&project_page, Some("project"));
        if self.project_page.set(project_page).is_err() {
            unreachable!("les pages ne sont ajoutées qu'une fois");
        }
    }

    /// Montre l'app si la session est ouverte, sinon la bienvenue et la connexion.
    fn show_root(&self, animated: bool) {
        let name = if self.onboarding.done() {
            "app"
        } else {
            "onboarding"
        };
        let transition = if animated {
            gtk::StackTransitionType::Crossfade
        } else {
            gtk::StackTransitionType::None
        };
        self.root.set_visible_child_full(name, transition);
    }

    /// Fige la bienvenue et la connexion sur une étape (`OVERKILL_ONBOARDING`).
    #[cfg(debug_assertions)]
    pub(super) fn preview_onboarding(&self, step: &str) -> bool {
        self.onboarding.preview(step)
    }

    /// Affiche une route. Renvoie `false` si elle désigne un projet inconnu.
    fn show(&self, route: &Route) -> bool {
        let project = match route {
            Route::Project(id) => {
                let Some(project) = self.projects.get().and_then(|all| all.find(id)) else {
                    return false;
                };
                if let Some(page) = self.project_page.get() {
                    page.open(&project);
                }
                Some(project)
            }
            Route::Home | Route::Projects => {
                // Les tickets ont pu changer depuis le dernier passage :
                // l'accueil et la liste relisent leurs compteurs.
                if let Some(projects) = self.projects.get().cloned() {
                    glib::spawn_future_local(async move { projects.load().await });
                }
                None
            }
        };

        self.stack.set_visible_child_name(route.page());
        self.header.set_page_title(route.title());
        self.header.show_project(project.as_ref());
        self.sidebar.set_route(route.path());
        self.update_new_button();
        true
    }

    /// Ouvre la modale « Nouveau projet ». Le projet créé s'ouvre sur son
    /// onglet Infos, pour compléter sa fiche.
    fn start_new_project(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        let dialog = NewProjectDialog::new(projects);
        dialog.connect_created(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |id| imp.open_infos(id)
        ));
        dialog.present(Some(&*self.obj()));
    }

    /// Ouvre un projet sur son onglet Infos.
    pub(super) fn open_infos(&self, id: &str) {
        let route = Route::Project(id.to_owned());
        if !self.show(&route) {
            return;
        }
        self.obj()
            .change_action_state("navigate", &route.path().to_variant());
        if let Some(page) = self.project_page.get() {
            page.set_tab("infos");
        }
    }

    /// Le bouton primaire de l'en-tête crée ce que la page affichée contient.
    fn update_new_button(&self) {
        let page = self.stack.visible_child_name();
        let tab = self.project_page.get().map(ProjectPage::tab);
        const NEW_TICKET: &str = "win.new-ticket";
        let (label, action, tickets) = match (page.as_deref(), tab.as_deref()) {
            (Some("project"), Some("diagrams")) => ("Diagramme", NEW_TICKET, false),
            (Some("project"), tab) => ("Ticket", NEW_TICKET, tab == Some("tickets")),
            (Some("projects"), _) => ("Projet", "win.new-project", false),
            // L'accueil ne crée rien : un ticket se crée dans son projet.
            _ => ("", NEW_TICKET, false),
        };
        self.header.set_new_shown(!label.is_empty());
        self.header.set_new_label(label);
        self.header.set_new_action(action);
        if let Some(action) = self.new_ticket.get() {
            action.set_enabled(tickets);
        }
    }

    /// Rend la fenêtre telle qu'elle est dans une image, pose cette image
    /// par-dessus le contenu et la fait disparaître en fondu.
    pub(super) fn fade_from_current_look(&self) {
        let obj = self.obj();
        let (width, height) = (obj.width(), obj.height());
        let (Some(renderer), Some(surface)) = (obj.renderer(), obj.surface()) else {
            return;
        };
        if !obj.is_mapped() || width == 0 || height == 0 {
            return;
        }
        // « Réduire les animations » : le thème change d'un coup.
        if !obj.settings().is_gtk_enable_animations() {
            return;
        }

        // Rendue à la densité de l'écran, pour rester nette pendant le fondu.
        let scale = surface.scale() as f32;
        let snapshot = gtk::Snapshot::new();
        snapshot.scale(scale, scale);
        gtk::WidgetPaintable::new(Some(&*obj)).snapshot(&snapshot, width.into(), height.into());
        let Some(node) = snapshot.to_node() else {
            return;
        };
        let bounds = graphene::Rect::new(0.0, 0.0, width as f32 * scale, height as f32 * scale);
        let image = renderer.render_texture(&node, Some(&bounds));

        self.theme_veil.set_paintable(Some(&image));
        self.theme_veil.set_opacity(1.0);
        self.theme_veil.set_visible(true);

        // Un changement pendant un fondu repart de l'image du moment, voile compris.
        let fade = self.theme_fade.get_or_init(|| self.new_theme_fade());
        fade.reset();
        fade.play();
    }

    fn new_theme_fade(&self) -> adw::TimedAnimation {
        let veil = &*self.theme_veil;
        let fade = adw::TimedAnimation::builder()
            .widget(veil)
            .value_from(1.0)
            .value_to(0.0)
            .duration(tokens::DURATION_THEME_MS)
            .easing(adw::Easing::EaseInOutSine)
            .target(&adw::PropertyAnimationTarget::new(veil, "opacity"))
            .build();
        fade.connect_done(glib::clone!(
            #[weak]
            veil,
            move |_| {
                veil.set_visible(false);
                veil.set_paintable(gdk::Paintable::NONE);
            }
        ));
        fade
    }

    fn save_size(&self) {
        let Some(settings) = self.settings.get() else {
            return;
        };
        let obj = self.obj();
        let saved = settings
            .set_boolean("window-maximized", obj.is_maximized())
            .and_then(|()| settings.set_int("window-width", obj.default_width()))
            .and_then(|()| settings.set_int("window-height", obj.default_height()));
        if let Err(error) = saved {
            glib::g_warning!("overkill", "taille de la fenêtre non enregistrée : {error}");
        }
    }
}
