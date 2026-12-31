//! Les contours de l'onglet Infos pendant sa première lecture : l'image, la
//! présentation et les blocs à gauche, les réglages à droite.

use gtk::prelude::*;

use crate::ui::skeleton::{bar, block, column, disc, gap, line, part, row};

pub(super) fn contours() -> gtk::Widget {
    let blocs = [0.30, 0.36, 0.42].into_iter().map(|name| {
        let bloc = row(12, [disc(16), part(name, 10)]);
        bloc.set_size_request(-1, 24);
        bloc
    });
    let main = column(
        26,
        [
            bar(0.0, 1.0, 178, 14),
            column(
                14,
                [line(88, 12), part(0.46, 11), part(0.92, 10), part(0.70, 10)],
            ),
            column(14, std::iter::once(line(130, 12)).chain(blocs)),
        ],
    );
    main.set_hexpand(true);

    let aside = column(
        30,
        [
            column(14, [line(64, 12), switch(100), switch(86)]),
            column(14, [line(46, 12), chips(&[42])]),
            column(14, [line(96, 12), chips(&[92, 56, 94])]),
            column(14, [line(70, 12), chips(&[100, 86, 72])]),
            column(14, [line(60, 12), part(1.0, 10)]),
        ],
    );
    aside.set_size_request(300, -1);
    // Sans ça, ses lignes extensibles lui feraient prendre la place du contenu.
    aside.set_hexpand(false);
    row(32, [main, aside])
}

/// Un réglage : son nom, et son interrupteur au bout de la ligne.
fn switch(name: i32) -> gtk::Widget {
    row(0, [line(name, 10), gap(), block(40, 22, 11)])
}

fn chips(widths: &[i32]) -> gtk::Widget {
    row(8, widths.iter().map(|width| block(*width, 28, 9)))
}
