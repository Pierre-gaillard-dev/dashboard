use std::cell::{Cell, OnceCell, RefCell};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::dates;
use crate::models::{Project, ProjectInfo, ProjectText};
use crate::services::projects::Projects;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/infos_tab.ui")]
pub struct InfosTab {
    #[template_child]
    cover: TemplateChild<gtk::Overlay>,
    #[template_child]
    cover_planet: TemplateChild<gtk::Box>,
    #[template_child]
    languages: TemplateChild<gtk::Box>,
    #[template_child]
    description: TemplateChild<gtk::Label>,
    #[template_child]
    blocs_block: TemplateChild<gtk::Box>,
    #[template_child]
    blocs: TemplateChild<gtk::Box>,
    #[template_child]
    public: TemplateChild<gtk::Switch>,
    #[template_child]
    completeness: TemplateChild<gtk::Label>,
    #[template_child]
    links: TemplateChild<gtk::Box>,
    #[template_child]
    stacks_block: TemplateChild<gtk::Box>,
    #[template_child]
    stacks: TemplateChild<adw::WrapBox>,
    #[template_child]
    started: TemplateChild<gtk::Label>,
    #[template_child]
    ended: TemplateChild<gtk::Label>,

    projects: OnceCell<Projects>,
    project: RefCell<Option<String>>,
    /// La fiche du projet affiché a été lue.
    loaded: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for InfosTab {
    const NAME: &'static str = "OverkillInfosTab";
    type Type = super::InfosTab;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("infos-tab");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for InfosTab {}
impl WidgetImpl for InfosTab {}
impl BoxImpl for InfosTab {}

fn language_name(code: &str) -> &str {
    match code {
        "fr" => "français",
        "en" => "anglais",
        other => other,
    }
}

/// « Français complet · anglais à compléter ».
fn completeness(texts: &[ProjectText]) -> String {
    let mut text = texts
        .iter()
        .map(|text| {
            let state = if text.complete {
                "complet"
            } else {
                "à compléter"
            };
            format!("{} {state}", language_name(&text.language))
        })
        .collect::<Vec<_>>()
        .join(" · ");
    if let Some(first) = text.chars().next() {
        text.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    text
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

impl InfosTab {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("l'onglet n'est configuré qu'une fois");
    }

    pub(super) fn show(&self, project: &Project) {
        self.project.replace(Some(project.id()));
        self.loaded.set(false);
        for color in ["blue", "copper", "teal"] {
            self.cover.remove_css_class(&format!("cover-{color}"));
            self.cover_planet
                .remove_css_class(&format!("planet-{color}"));
        }
        self.cover
            .add_css_class(&format!("cover-{}", project.color()));
        self.cover_planet
            .add_css_class(&format!("planet-{}", project.color()));
        self.fill(&ProjectInfo::default());
    }

    pub(super) fn load(&self) {
        let (Some(projects), Some(id)) = (self.projects.get(), self.project.borrow().clone())
        else {
            return;
        };
        if self.loaded.replace(true) {
            return;
        }
        let projects = projects.clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let info = projects.info(&id).await;
                // Un autre projet a pu s'ouvrir pendant la lecture.
                if imp.project.borrow().as_deref() != Some(id.as_str()) {
                    return;
                }
                match info {
                    Some(info) => imp.fill(&info),
                    None => imp.loaded.set(false),
                }
            }
        ));
    }

    fn fill(&self, info: &ProjectInfo) {
        // Le français d'abord : c'est la langue par défaut.
        let mut texts = info.texts.clone();
        texts.sort_by_key(|text| text.language != "fr");
        self.fill_texts(&texts);
        self.public.set_active(info.public);
        self.completeness.set_label(&completeness(&texts));

        clear(&self.blocs);
        for bloc in &info.blocs {
            let (icon, kind) = match bloc.kind.as_str() {
                "video" => ("ph-play-symbolic", "Vidéo"),
                "demo" => ("ph-globe-symbolic", "Démo"),
                "carousel" => ("ph-image-symbolic", "Images"),
                _ => ("ph-text-align-left-symbolic", "Texte"),
            };
            let name = gtk::Label::builder()
                .label(&bloc.title)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            name.add_css_class("name");
            let kind = gtk::Label::new(Some(kind));
            kind.add_css_class("t-caption");
            kind.add_css_class("muted");
            let row = gtk::Box::default();
            row.add_css_class("bloc");
            row.append(&gtk::Image::from_icon_name(icon));
            row.append(&name);
            row.append(&kind);
            self.blocs.append(&row);
        }
        self.blocs_block.set_visible(!info.blocs.is_empty());

        clear(&self.links);
        self.links.append(&link(
            "ph-github-logo-symbolic",
            "Dépôt GitHub",
            info.github_url.as_deref(),
        ));
        self.links.append(&link(
            "ph-globe-symbolic",
            "Site en ligne",
            info.site_url.as_deref(),
        ));

        while let Some(chip) = self.stacks.first_child() {
            self.stacks.remove(&chip);
        }
        for stack in &info.stacks {
            let chip = gtk::Label::new(Some(stack));
            chip.add_css_class("stack-chip");
            self.stacks.append(&chip);
        }
        self.stacks_block.set_visible(!info.stacks.is_empty());

        let today = dates::today();
        let day = |day: Option<chrono::NaiveDate>, none: &str| {
            day.map(|day| dates::long(day, today))
                .unwrap_or_else(|| none.to_owned())
        };
        self.started.set_label(&day(info.started, "Non renseigné"));
        self.ended.set_label(&day(info.ended, "En cours"));
    }

    /// Un onglet par langue, qui montre la description dans cette langue.
    fn fill_texts(&self, texts: &[ProjectText]) {
        clear(&self.languages);
        let show = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |description: Option<&str>| match description {
                Some(description) => {
                    imp.description.set_label(description);
                    imp.description.remove_css_class("none");
                }
                None => {
                    imp.description.set_label("Pas encore de description.");
                    imp.description.add_css_class("none");
                }
            }
        );
        let mut first: Option<gtk::ToggleButton> = None;
        for text in texts {
            let tab = gtk::ToggleButton::with_label(&text.language.to_uppercase());
            tab.add_css_class("tab");
            tab.set_group(first.as_ref());
            let description = text.description.clone();
            tab.connect_toggled({
                let show = show.clone();
                move |tab| {
                    if tab.is_active() {
                        show(description.as_deref());
                    }
                }
            });
            self.languages.append(&tab);
            first.get_or_insert(tab);
        }
        match first {
            Some(first) => first.set_active(true),
            None => show(None),
        }
    }
}

/// Un lien du projet : il s'ouvre dans le navigateur, ou n'est pas renseigné.
fn link(icon: &str, label: &str, url: Option<&str>) -> gtk::Widget {
    let content = gtk::Box::default();
    content.append(&gtk::Image::from_icon_name(icon));
    content.append(
        &gtk::Label::builder()
            .label(label)
            .xalign(0.0)
            .hexpand(true)
            .build(),
    );
    let Some(url) = url else {
        let none = gtk::Label::new(Some("Non renseigné"));
        none.add_css_class("t-caption");
        content.append(&none);
        content.add_css_class("line");
        content.add_css_class("none");
        return content.upcast();
    };

    content.append(&gtk::Image::from_icon_name("ph-arrow-square-out-symbolic"));
    let button = gtk::Button::builder()
        .child(&content)
        .tooltip_text(url)
        .build();
    button.add_css_class("link");
    let url = url.to_owned();
    button.connect_clicked(move |button| {
        let window = button.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(&url).launch(window.as_ref(), gtk::gio::Cancellable::NONE, |_| {});
    });
    button.upcast()
}
