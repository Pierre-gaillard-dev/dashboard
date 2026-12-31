//! La saisie d'un texte en Markdown, mis en forme pendant la frappe. Le
//! texte du champ reste le Markdown : seules ses étiquettes changent. Les
//! titres, le gras, l'italique, le code et les listes prennent leur forme,
//! et leurs signes restent visibles, en gris.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{glib, graphene, pango};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag};

/// La forme d'un morceau du texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Un titre : niveau 1, 2, ou 3 et au-delà.
    Heading(u8),
    Strong,
    Emphasis,
    Code,
    /// La puce ou le numéro d'un élément de liste.
    Bullet,
    /// Un signe du Markdown : `##`, `**`, `*`, un accent grave.
    Sign,
}

/// Un morceau du texte et sa forme. Les bornes comptent des caractères,
/// comme celles d'un `GtkTextBuffer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub style: Style,
}

/// Les morceaux à mettre en forme dans un texte en Markdown. Un signe est
/// aussi dans le morceau qu'il délimite : son étiquette passe devant.
pub fn spans(text: &str) -> Vec<Span> {
    let mut found = Found {
        text,
        chars: chars(text),
        spans: Vec::new(),
    };
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => found.heading(level, range),
            Event::Start(Tag::Strong) => found.delimited(Style::Strong, range, 2),
            Event::Start(Tag::Emphasis) => found.delimited(Style::Emphasis, range, 1),
            Event::Code(_) => {
                let ticks = text[range.clone()]
                    .bytes()
                    .take_while(|byte| *byte == b'`')
                    .count();
                found.delimited(Style::Code, range, ticks);
            }
            Event::Start(Tag::CodeBlock(kind)) => found.code_block(&kind, range),
            Event::Start(Tag::Item) => found.item(range),
            Event::TaskListMarker(_) => found.push(Style::Sign, range),
            _ => {}
        }
    }
    found.spans
}

/// Le rang du caractère qui commence à chaque octet du texte.
fn chars(text: &str) -> Vec<usize> {
    let mut chars = vec![0; text.len() + 1];
    let mut count = 0;
    for (rank, (byte, letter)) in text.char_indices().enumerate() {
        for inside in &mut chars[byte..byte + letter.len_utf8()] {
            *inside = rank;
        }
        count = rank + 1;
    }
    chars[text.len()] = count;
    chars
}

struct Found<'a> {
    text: &'a str,
    chars: Vec<usize>,
    spans: Vec<Span>,
}

impl Found<'_> {
    /// Range un morceau, donné en octets.
    fn push(&mut self, style: Style, bytes: Range<usize>) {
        let (start, end) = (self.chars[bytes.start], self.chars[bytes.end]);
        if start < end {
            self.spans.push(Span { start, end, style });
        }
    }

    /// Le morceau sans les blancs qui le terminent : un bloc va jusqu'à la
    /// fin de sa dernière ligne, saut compris.
    fn trimmed(&self, bytes: Range<usize>) -> Range<usize> {
        let kept = self.text[bytes.clone()].trim_end().len();
        bytes.start..bytes.start + kept
    }

    /// Un morceau entre deux signes de `sign` octets : `**gras**`.
    fn delimited(&mut self, style: Style, bytes: Range<usize>, sign: usize) {
        self.push(style, bytes.clone());
        if bytes.len() >= 2 * sign {
            self.push(Style::Sign, bytes.start..bytes.start + sign);
            self.push(Style::Sign, bytes.end - sign..bytes.end);
        }
    }

    fn heading(&mut self, level: HeadingLevel, bytes: Range<usize>) {
        let level = match level {
            HeadingLevel::H1 => 1,
            HeadingLevel::H2 => 2,
            _ => 3,
        };
        let bytes = self.trimmed(bytes);
        self.push(Style::Heading(level), bytes.clone());
        let title = &self.text[bytes.clone()];
        let hashes = title.bytes().take_while(|byte| *byte == b'#').count();
        if hashes > 0 {
            // Les croisillons, et le blanc qui les sépare du titre.
            let blanks = title[hashes..]
                .bytes()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            self.push(Style::Sign, bytes.start..bytes.start + hashes + blanks);
        } else if let Some(line) = title.rfind('\n') {
            // Un titre souligné : la ligne de `=` ou de `-` est son signe.
            self.push(Style::Sign, bytes.start + line + 1..bytes.end);
        }
    }

    /// Un bloc de code. Entre des clôtures, leurs deux lignes sont des signes.
    fn code_block(&mut self, kind: &CodeBlockKind, bytes: Range<usize>) {
        let bytes = self.trimmed(bytes);
        self.push(Style::Code, bytes.clone());
        if !matches!(kind, CodeBlockKind::Fenced(_)) {
            return;
        }
        let block = &self.text[bytes.clone()];
        let first = block.find('\n').unwrap_or(block.len());
        self.push(Style::Sign, bytes.start..bytes.start + first);
        if let Some(last) = block.rfind('\n') {
            let closing = block[last + 1..].trim_start();
            if last > first && (closing.starts_with("```") || closing.starts_with("~~~")) {
                self.push(Style::Sign, bytes.start + last + 1..bytes.end);
            }
        }
    }

    /// Un élément de liste : sa puce, ou son numéro et le signe qui le suit.
    fn item(&mut self, bytes: Range<usize>) {
        let item = &self.text[bytes.clone()];
        let digits = item.bytes().take_while(u8::is_ascii_digit).count();
        let marker = match item.as_bytes().get(digits) {
            Some(b'.' | b')') if digits > 0 => digits + 1,
            Some(b'-' | b'*' | b'+') if digits == 0 => 1,
            _ => return,
        };
        self.push(Style::Bullet, bytes.start..bytes.start + marker);
    }
}

/// La taille d'un titre, par rapport au texte.
const HEADING_SCALES: [f64; 3] = [18.0 / 14.0, 16.0 / 14.0, 1.0];
/// La taille du code, par rapport au texte.
const CODE_SCALE: f64 = 13.0 / 14.0;
/// Ce qui reste visible au-dessus et au-dessous du curseur, en pixels.
const CARET_MARGIN: f64 = 16.0;

/// Les étiquettes du champ, dans l'ordre où elles passent l'une devant
/// l'autre : un signe garde son gris dans un titre ou un mot en gras.
struct Tags {
    headings: [gtk::TextTag; 3],
    strong: gtk::TextTag,
    emphasis: gtk::TextTag,
    code: gtk::TextTag,
    bullet: gtk::TextTag,
    sign: gtk::TextTag,
}

impl Tags {
    fn new(buffer: &gtk::TextBuffer) -> Self {
        let table = buffer.tag_table();
        let tag = |name: &str| {
            let tag = gtk::TextTag::new(Some(name));
            table.add(&tag);
            tag
        };
        let headings = ["md-h1", "md-h2", "md-h3"].map(tag);
        for (heading, scale) in headings.iter().zip(HEADING_SCALES) {
            heading.set_weight(700);
            heading.set_scale(scale);
        }
        let strong = tag("md-strong");
        strong.set_weight(600);
        let emphasis = tag("md-emphasis");
        emphasis.set_style(pango::Style::Italic);
        let code = tag("md-code");
        code.set_family(Some("monospace"));
        code.set_scale(CODE_SCALE);
        let bullet = tag("md-bullet");
        bullet.set_weight(700);
        let sign = tag("md-sign");
        sign.set_weight(400);
        sign.set_style(pango::Style::Normal);
        Self {
            headings,
            strong,
            emphasis,
            code,
            bullet,
            sign,
        }
    }

    fn of(&self, style: Style) -> &gtk::TextTag {
        match style {
            Style::Heading(level) => &self.headings[usize::from(level.clamp(1, 3)) - 1],
            Style::Strong => &self.strong,
            Style::Emphasis => &self.emphasis,
            Style::Code => &self.code,
            Style::Bullet => &self.bullet,
            Style::Sign => &self.sign,
        }
    }

    fn all(&self) -> impl Iterator<Item = &gtk::TextTag> {
        self.headings.iter().chain([
            &self.strong,
            &self.emphasis,
            &self.code,
            &self.bullet,
            &self.sign,
        ])
    }
}

/// Les couleurs et la police du thème, lues sur des enfants sans taille du
/// champ : une étiquette de texte ne connaît pas les tokens de la CSS.
struct Inks {
    sign: gtk::Box,
    bullet: gtk::Box,
    code: gtk::Box,
    heading: gtk::Box,
}

impl Inks {
    fn new(view: &gtk::TextView) -> Self {
        let ink = |class: &str| {
            let ink = gtk::Box::builder()
                .can_focus(false)
                .can_target(false)
                .accessible_role(gtk::AccessibleRole::Presentation)
                .build();
            ink.add_css_class("md-ink");
            ink.add_css_class(class);
            view.add_overlay(&ink, 0, 0);
            ink
        };
        Self {
            sign: ink("sign"),
            bullet: ink("bullet"),
            code: ink("code"),
            heading: ink("heading"),
        }
    }

    /// Donne aux étiquettes les couleurs du thème en cours.
    fn colour(&self, tags: &Tags) {
        tags.sign.set_foreground_rgba(Some(&self.sign.color()));
        tags.bullet.set_foreground_rgba(Some(&self.bullet.color()));
        tags.code.set_background_rgba(Some(&self.code.color()));
        let font = self.heading.pango_context().font_description();
        let family = font.as_ref().and_then(|font| font.family());
        for heading in &tags.headings {
            heading.set_family(family.as_deref());
        }
    }
}

struct Field {
    /// Une référence faible : le texte du champ retient ce qui le met en
    /// forme, et le champ retient son texte.
    view: glib::WeakRef<gtk::TextView>,
    tags: Tags,
    inks: Inks,
    /// Un accent est en cours de composition : les étiquettes attendent.
    composing: Cell<bool>,
    /// Le texte a changé pendant la composition.
    waiting: Cell<bool>,
}

impl Field {
    /// Repose les étiquettes sur tout le texte.
    fn restyle(&self) {
        if self.composing.get() {
            self.waiting.set(true);
            return;
        }
        let Some(view) = self.view.upgrade() else {
            return;
        };
        self.waiting.set(false);
        self.inks.colour(&self.tags);
        let buffer = view.buffer();
        let (start, end) = buffer.bounds();
        for tag in self.tags.all() {
            buffer.remove_tag(tag, &start, &end);
        }
        let text = buffer.text(&start, &end, false);
        for span in spans(&text) {
            let start = buffer.iter_at_offset(offset(span.start));
            let end = buffer.iter_at_offset(offset(span.end));
            buffer.apply_tag(self.tags.of(span.style), &start, &end);
        }
    }

    /// Fait défiler le panneau qui contient le champ pour garder le curseur
    /// visible : le champ grandit avec son texte et ne défile pas lui-même.
    /// Répond `false` tant que le panneau n'a pas la hauteur qu'il faut pour
    /// y arriver : sa mise en page suit celle du champ.
    fn follow_caret(&self) -> bool {
        let Some(view) = self.view.upgrade().filter(|view| view.is_focus()) else {
            return true;
        };
        let Some(panel) = view
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
        else {
            return true;
        };
        let buffer = view.buffer();
        let caret = view.iter_location(&buffer.iter_at_mark(&buffer.get_insert()));
        let (_, top) =
            view.buffer_to_window_coords(gtk::TextWindowType::Widget, caret.x(), caret.y());
        let Some(top) = view.compute_point(&panel, &graphene::Point::new(0.0, top as f32)) else {
            return true;
        };
        let top = f64::from(top.y()) - CARET_MARGIN;
        let bottom = top + f64::from(caret.height()) + 2.0 * CARET_MARGIN;
        let scroll = panel.vadjustment();
        let wanted = if top < 0.0 {
            scroll.value() + top
        } else if bottom > f64::from(panel.height()) {
            scroll.value() + bottom - f64::from(panel.height())
        } else {
            return true;
        };
        scroll.set_value(wanted);
        (scroll.value() - wanted.max(scroll.lower())).abs() < 1.0
    }
}

fn offset(chars: usize) -> i32 {
    i32::try_from(chars).unwrap_or(i32::MAX)
}

/// Lance `run` à la prochaine pause de la boucle, si le champ existe encore.
fn later(field: &Rc<Field>, run: fn(&Field)) {
    let field = Rc::downgrade(field);
    glib::idle_add_local_once(move || {
        if let Some(field) = field.upgrade() {
            run(&field);
        }
    });
}

/// Le nombre d'images pendant lesquelles le curseur est suivi.
const FOLLOWED_FRAMES: u32 = 12;

/// Suit le curseur une fois le champ remis en page : sa hauteur, la place de
/// ses lignes et la hauteur du panneau ne sont justes qu'aux images
/// suivantes.
fn follow_after_layout(field: &Rc<Field>) {
    let Some(view) = field.view.upgrade() else {
        return;
    };
    let field = Rc::downgrade(field);
    let frames = Cell::new(0);
    view.add_tick_callback(move |_, _| {
        frames.set(frames.get() + 1);
        let Some(field) = field.upgrade() else {
            return glib::ControlFlow::Break;
        };
        // La première image n'a pas encore remis le champ en page.
        if frames.get() < 2 || (!field.follow_caret() && frames.get() < FOLLOWED_FRAMES) {
            return glib::ControlFlow::Continue;
        }
        glib::ControlFlow::Break
    });
}

/// Met en forme le Markdown d'un champ pendant la frappe, et garde son
/// curseur visible dans le panneau qui défile autour de lui.
pub fn attach(view: &gtk::TextView) {
    let buffer = view.buffer();
    let field = Rc::new(Field {
        view: view.downgrade(),
        tags: Tags::new(&buffer),
        inks: Inks::new(view),
        composing: Cell::new(false),
        waiting: Cell::new(false),
    });

    buffer.connect_cursor_position_notify(glib::clone!(
        #[weak]
        field,
        move |_| follow_after_layout(&field)
    ));
    // À l'ouverture du champ, le curseur est à la fin du texte.
    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(glib::clone!(
        #[weak]
        field,
        move |_| follow_after_layout(&field)
    ));
    view.add_controller(focus);
    view.connect_preedit_changed(glib::clone!(
        #[weak]
        field,
        move |_, preedit| {
            field.composing.set(!preedit.is_empty());
            if preedit.is_empty() && field.waiting.get() {
                field.restyle();
            }
        }
    ));
    // Les couleurs ne sont connues qu'une fois le champ affiché, et changent
    // avec le thème.
    view.connect_map(glib::clone!(
        #[weak]
        field,
        move |_| later(&field, Field::restyle)
    ));
    let theme = adw::StyleManager::default().connect_dark_notify(glib::clone!(
        #[weak]
        field,
        move |_| later(&field, Field::restyle)
    ));
    let theme = Cell::new(Some(theme));
    view.connect_destroy(move |_| {
        if let Some(theme) = theme.take() {
            adw::StyleManager::default().disconnect(theme);
        }
    });
    // Le texte garde ce qui le met en forme.
    buffer.connect_changed(move |_| field.restyle());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les morceaux d'un texte : ce qu'ils couvrent, et leur forme.
    fn found(text: &str) -> Vec<(String, Style)> {
        let chars: Vec<char> = text.chars().collect();
        spans(text)
            .into_iter()
            .map(|span| (chars[span.start..span.end].iter().collect(), span.style))
            .collect()
    }

    fn pairs(expected: &[(&str, Style)]) -> Vec<(String, Style)> {
        expected
            .iter()
            .map(|(text, style)| ((*text).to_owned(), *style))
            .collect()
    }

    #[test]
    fn a_heading_takes_its_line_and_its_hashes_are_signs() {
        assert_eq!(
            found("Avant.\n\n## À couvrir\n\nAprès."),
            pairs(&[("## À couvrir", Style::Heading(2)), ("## ", Style::Sign)])
        );
        assert_eq!(found("# Un")[0].1, Style::Heading(1));
        assert_eq!(found("#### Quatre")[0].1, Style::Heading(3));
        // Un titre souligné : la ligne de signes est grise.
        assert_eq!(
            found("Titre\n====="),
            pairs(&[("Titre\n=====", Style::Heading(1)), ("=====", Style::Sign)])
        );
        // Sans blanc après le croisillon, ce n'est pas un titre.
        assert!(found("#palette").is_empty());
    }

    #[test]
    fn bold_italic_and_code_keep_their_signs() {
        assert_eq!(
            found("Les **projets** et *déjà* `Ctrl K`."),
            pairs(&[
                ("**projets**", Style::Strong),
                ("**", Style::Sign),
                ("**", Style::Sign),
                ("*déjà*", Style::Emphasis),
                ("*", Style::Sign),
                ("*", Style::Sign),
                ("`Ctrl K`", Style::Code),
                ("`", Style::Sign),
                ("`", Style::Sign),
            ])
        );
        // Un signe qui n'est pas refermé ne met rien en forme.
        assert!(found("Les **projets").is_empty());
    }

    #[test]
    fn spans_count_characters_not_bytes() {
        let spans = spans("Été : **déjà**");
        assert_eq!(
            spans[0],
            Span {
                start: 6,
                end: 14,
                style: Style::Strong
            }
        );
    }

    #[test]
    fn a_list_item_has_its_bullet_or_its_number() {
        assert_eq!(
            found("- Les **projets**\n- Les commandes\n\n1. Un\n12) Deux"),
            pairs(&[
                ("-", Style::Bullet),
                ("**projets**", Style::Strong),
                ("**", Style::Sign),
                ("**", Style::Sign),
                ("-", Style::Bullet),
                ("1.", Style::Bullet),
                ("12)", Style::Bullet),
            ])
        );
        assert_eq!(
            found("- [x] Fait"),
            pairs(&[("-", Style::Bullet), ("[x]", Style::Sign)])
        );
    }

    #[test]
    fn a_fenced_block_is_code_between_two_sign_lines() {
        assert_eq!(
            found("```sh\npnpm check\n```\n"),
            pairs(&[
                ("```sh\npnpm check\n```", Style::Code),
                ("```sh", Style::Sign),
                ("```", Style::Sign),
            ])
        );
        // Pas encore refermé : tout ce qui suit est du code.
        assert_eq!(
            found("```\nen cours"),
            pairs(&[("```\nen cours", Style::Code), ("```", Style::Sign)])
        );
    }

    #[gtk::test]
    fn the_field_keeps_its_markdown_and_tags_it() {
        crate::testing::init_widgets();
        let view = gtk::TextView::new();
        attach(&view);
        let buffer = view.buffer();
        buffer.set_text("## Titre\n\nLes **projets**.");

        let tagged = |offset: i32, name: &str| {
            let tag = buffer.tag_table().lookup(name).expect("l'étiquette existe");
            buffer.iter_at_offset(offset).has_tag(&tag)
        };
        // Le texte n'a pas changé.
        let (start, end) = buffer.bounds();
        assert_eq!(
            buffer.text(&start, &end, false),
            "## Titre\n\nLes **projets**."
        );
        assert!(tagged(0, "md-sign") && tagged(0, "md-h2"));
        assert!(tagged(3, "md-h2") && !tagged(3, "md-sign"));
        assert!(tagged(14, "md-sign") && tagged(16, "md-strong"));
        assert!(!tagged(10, "md-strong"));

        // Le gras retiré, son étiquette part.
        buffer.set_text("## Titre\n\nLes projets.");
        assert!(!tagged(16, "md-strong"));
    }

    #[gtk::test]
    fn tags_wait_for_the_end_of_a_composition() {
        crate::testing::init_widgets();
        let view = gtk::TextView::new();
        attach(&view);
        let buffer = view.buffer();
        let strong = buffer.tag_table().lookup("md-strong").expect("l'étiquette");

        view.emit_by_name::<()>("preedit-changed", &[&"^"]);
        buffer.set_text("**gras**");
        assert!(!buffer.iter_at_offset(3).has_tag(&strong));
        view.emit_by_name::<()>("preedit-changed", &[&""]);
        assert!(buffer.iter_at_offset(3).has_tag(&strong));
    }
}
