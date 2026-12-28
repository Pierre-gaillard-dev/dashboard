//! Un texte en Markdown, mis en forme avec des widgets GTK : un libellé par
//! paragraphe, titre ou élément de liste. Les liens ne s'ouvrent pas : le
//! widget montre un texte, il ne navigue pas.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// Le retrait d'un niveau de liste, en pixels.
const INDENT: i32 = 20;

/// Ce qui précède le texte d'un élément de liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Bullet,
    Number(u64),
    /// Une case d'une liste de tâches, cochée ou non.
    Task(bool),
    /// La suite d'un élément : un second paragraphe, sans puce.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Paragraph,
    /// Un titre, du niveau 1 au niveau 6.
    Heading(u8),
    /// Un élément de liste, à sa profondeur (1 pour une liste simple).
    Item {
        depth: u8,
        marker: Marker,
    },
    /// Un bloc de code : `markup` est alors son texte, tel quel.
    Code,
    Quote,
    Rule,
}

/// Un bloc à afficher, avec son texte en balisage Pango.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    pub markup: String,
}

/// Découpe un texte en Markdown en blocs à afficher.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut reader = Reader::default();
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for event in Parser::new_ext(text, options) {
        reader.read(event);
    }
    reader.blocks
}

/// L'état de la lecture : le bloc en cours et ce qui l'entoure.
#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    markup: String,
    /// Les listes ouvertes : le numéro du prochain élément, ou `None` pour
    /// une liste à puces.
    lists: Vec<Option<u64>>,
    /// La puce de l'élément en cours, tant qu'aucun de ses blocs n'est écrit.
    marker: Option<Marker>,
    heading: Option<u8>,
    quotes: u8,
    code: bool,
}

impl Reader {
    fn read(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.open(tag),
            Event::End(tag) => self.close(tag),
            Event::Text(text) if self.code => self.markup.push_str(&text),
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.push(&text),
            Event::InlineMath(text) | Event::DisplayMath(text) => self.push(&text),
            Event::Code(code) => {
                self.markup.push_str("<tt>");
                self.push(&code);
                self.markup.push_str("</tt>");
            }
            Event::SoftBreak => self.markup.push(' '),
            Event::HardBreak => self.markup.push('\n'),
            Event::TaskListMarker(done) => self.marker = Some(Marker::Task(done)),
            Event::Rule => self.blocks.push(Block {
                kind: Kind::Rule,
                markup: String::new(),
            }),
            Event::FootnoteReference(_) => {}
        }
    }

    /// Ajoute du texte, où `<` et `&` ne sont pas du balisage.
    fn push(&mut self, text: &str) {
        self.markup.push_str(&glib::markup_escape_text(text));
    }

    fn open(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.heading = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                });
            }
            Tag::BlockQuote(_) => self.quotes += 1,
            Tag::CodeBlock(_) => self.code = true,
            Tag::List(first) => {
                // Une liste dans un élément : le texte de l'élément d'abord.
                self.flush();
                self.lists.push(first);
            }
            Tag::Item => {
                let marker = match self.lists.last_mut() {
                    Some(Some(number)) => {
                        *number += 1;
                        Marker::Number(*number - 1)
                    }
                    _ => Marker::Bullet,
                };
                self.marker = Some(marker);
            }
            Tag::Emphasis => self.markup.push_str("<i>"),
            Tag::Strong => self.markup.push_str("<span weight=\"600\">"),
            Tag::Strikethrough => self.markup.push_str("<s>"),
            Tag::Link { dest_url, .. } => {
                let address = glib::markup_escape_text(&dest_url);
                self.markup.push_str(&format!("<a href=\"{address}\">"));
            }
            // Une image n'est pas chargée : son texte de remplacement la dit.
            Tag::Image { .. } => self.markup.push_str("<i>"),
            _ => {}
        }
    }

    fn close(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.flush(),
            TagEnd::Heading(_) => {
                self.flush();
                self.heading = None;
            }
            TagEnd::CodeBlock => {
                let code = std::mem::take(&mut self.markup);
                self.blocks.push(Block {
                    kind: Kind::Code,
                    markup: code.trim_end_matches('\n').to_owned(),
                });
                self.code = false;
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::Item => {
                self.flush();
                self.marker = None;
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::Emphasis | TagEnd::Image => self.markup.push_str("</i>"),
            TagEnd::Strong => self.markup.push_str("</span>"),
            TagEnd::Strikethrough => self.markup.push_str("</s>"),
            TagEnd::Link => self.markup.push_str("</a>"),
            _ => self.flush(),
        }
    }

    /// Range le texte en cours dans un bloc, s'il y en a.
    fn flush(&mut self) {
        let markup = std::mem::take(&mut self.markup);
        if markup.trim().is_empty() {
            return;
        }
        let kind = if let Some(level) = self.heading {
            Kind::Heading(level)
        } else if !self.lists.is_empty() {
            Kind::Item {
                depth: u8::try_from(self.lists.len()).unwrap_or(u8::MAX),
                marker: self.marker.replace(Marker::None).unwrap_or(Marker::None),
            }
        } else if self.quotes > 0 {
            Kind::Quote
        } else {
            Kind::Paragraph
        };
        self.blocks.push(Block { kind, markup });
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Markdown;

    #[glib::object_subclass]
    impl ObjectSubclass for Markdown {
        const NAME: &'static str = "OverkillMarkdown";
        type Type = super::Markdown;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("markdown");
        }
    }

    impl ObjectImpl for Markdown {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_orientation(gtk::Orientation::Vertical);
        }
    }

    impl WidgetImpl for Markdown {}
    impl BoxImpl for Markdown {}
}

glib::wrapper! {
    pub struct Markdown(ObjectSubclass<imp::Markdown>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Markdown {
    /// Montre ce texte, à la place du précédent.
    pub fn show(&self, text: &str) {
        while let Some(child) = self.first_child() {
            self.remove(&child);
        }
        for block in blocks(text) {
            self.append(&widget(&block));
        }
    }
}

/// Un libellé qui passe à la ligne, dont les liens ne s'ouvrent pas.
fn label(markup: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .use_markup(true)
        .label(markup)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .hexpand(true)
        .build();
    label.add_css_class(class);
    label.connect_activate_link(|_, _| glib::Propagation::Stop);
    label
}

fn widget(block: &Block) -> gtk::Widget {
    match block.kind {
        Kind::Paragraph => label(&block.markup, "p").upcast(),
        Kind::Heading(level) => {
            let title = label(&block.markup, &format!("h{}", level.min(3)));
            title.set_accessible_role(gtk::AccessibleRole::Heading);
            title.upcast()
        }
        Kind::Quote => label(&block.markup, "quote").upcast(),
        Kind::Code => {
            let code = gtk::Label::builder()
                .label(&block.markup)
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::Char)
                .xalign(0.0)
                .build();
            code.add_css_class("code");
            code.upcast()
        }
        Kind::Rule => gtk::Separator::new(gtk::Orientation::Horizontal).upcast(),
        Kind::Item { depth, marker } => {
            let row = gtk::Box::default();
            row.add_css_class("item");
            row.set_margin_start(i32::from(depth.saturating_sub(1)) * INDENT);
            let mark: gtk::Widget = match marker {
                Marker::Bullet => {
                    let bullet = gtk::Box::default();
                    bullet.add_css_class("bullet");
                    bullet.set_valign(gtk::Align::Start);
                    bullet.upcast()
                }
                Marker::Number(number) => numbered(&format!("{number}.")),
                Marker::Task(done) => numbered(if done { "☑" } else { "☐" }),
                Marker::None => numbered(""),
            };
            row.append(&mark);
            row.append(&label(&block.markup, "p"));
            row.upcast()
        }
    }
}

/// Ce qui tient la place d'une puce : un numéro, une case, ou rien.
fn numbered(text: &str) -> gtk::Widget {
    let mark = gtk::Label::builder()
        .label(text)
        .valign(gtk::Align::Start)
        .xalign(0.0)
        .build();
    mark.add_css_class("number");
    mark.upcast()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: Kind, markup: &str) -> Block {
        Block {
            kind,
            markup: markup.to_owned(),
        }
    }

    fn item(depth: u8, marker: Marker, markup: &str) -> Block {
        block(Kind::Item { depth, marker }, markup)
    }

    #[test]
    fn a_text_is_cut_into_titles_paragraphs_and_lists() {
        let text = "Overkill réunit **projets** et *tickets*,\nau même endroit.\n\n## Ce qu'il contient\n\n- Les [projets](https://exemple.fr/?a=1&b=2)\n- Le `code`\n";
        assert_eq!(
            blocks(text),
            [
                block(
                    Kind::Paragraph,
                    "Overkill réunit <span weight=\"600\">projets</span> et <i>tickets</i>, au même endroit."
                ),
                block(Kind::Heading(2), "Ce qu&apos;il contient"),
                item(
                    1,
                    Marker::Bullet,
                    "Les <a href=\"https://exemple.fr/?a=1&amp;b=2\">projets</a>"
                ),
                item(1, Marker::Bullet, "Le <tt>code</tt>"),
            ]
        );
    }

    #[test]
    fn lists_are_numbered_nested_and_checked() {
        let text = "3. Trois\n4. Quatre\n   - Dedans\n\n     Suite\n\n- [x] Fait\n- [ ] À faire\n";
        assert_eq!(
            blocks(text),
            [
                item(1, Marker::Number(3), "Trois"),
                item(1, Marker::Number(4), "Quatre"),
                item(2, Marker::Bullet, "Dedans"),
                item(2, Marker::None, "Suite"),
                item(1, Marker::Task(true), "Fait"),
                item(1, Marker::Task(false), "À faire"),
            ]
        );
    }

    #[test]
    fn code_quotes_and_rules_are_blocks_of_their_own() {
        let text = "```rust\nlet a = 1 < 2;\n```\n\n> Une citation\n\n---\n\nUn <b>texte</b> ~~barré~~  \nsur deux lignes ![une image](a.png)";
        assert_eq!(
            blocks(text),
            [
                // Le code est rendu tel quel, sans balisage.
                block(Kind::Code, "let a = 1 < 2;"),
                block(Kind::Quote, "Une citation"),
                block(Kind::Rule, ""),
                block(
                    Kind::Paragraph,
                    "Un &lt;b&gt;texte&lt;/b&gt; <s>barré</s>\nsur deux lignes <i>une image</i>"
                ),
            ]
        );
        assert_eq!(blocks("  \n\n"), []);
    }

    #[test]
    fn every_block_is_valid_markup() {
        let text = "# A & B <i>\n\n*a **b** c* [d *e*](f \"g\") `<h>` ![i](j)\n\n1. k\n   > l **m**\n\n<div>n</div>\n\n- [ ] o ~~p~~\n";
        let blocks = blocks(text);
        assert!(blocks.len() >= 5);
        for block in blocks.iter().filter(|block| block.kind != Kind::Code) {
            // Pango ne connaît pas les liens : c'est le libellé de GTK qui les lit.
            let markup = block
                .markup
                .replace("<a href=", "<span lang=")
                .replace("</a>", "</span>");
            assert!(
                gtk::pango::parse_markup(&markup, '\0').is_ok(),
                "balisage refusé : {}",
                block.markup
            );
        }
    }

    #[gtk::test]
    fn the_widget_shows_one_child_per_block() {
        crate::testing::init_widgets();
        let markdown: Markdown = glib::Object::new();
        markdown.show("## Titre\n\nUn texte.\n\n- Un\n- Deux\n\n---\n\n```\ncode\n```");
        let mut classes = Vec::new();
        let mut child = markdown.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            classes.push(widget.css_classes().join(" "));
        }
        assert_eq!(
            classes,
            [
                "h2",
                "p",
                "horizontal item",
                "horizontal item",
                "horizontal",
                "code"
            ]
        );

        // Un autre texte remplace le premier.
        markdown.show("Seul.");
        assert!(
            markdown
                .first_child()
                .is_some_and(|only| only.next_sibling().is_none())
        );
    }
}
