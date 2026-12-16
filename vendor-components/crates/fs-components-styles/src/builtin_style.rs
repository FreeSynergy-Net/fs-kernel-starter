//! The built-in styles, one object each: its descriptor file and how its rules are built.
//!
//! Pattern: Registry – `BUILTINS` is the one list; the name of a style is the `id` of its descriptor
//! (`themes/styles/<name>/theme.toml`, the file a package installs as it is), never a word written in the code.

use std::sync::OnceLock;

use fs_components_words::{CommonTexts, Templates, TextsError, add_texts};

use crate::style::{Style, StyleId};
use crate::styles;

/// One built-in style.
pub(crate) struct BuiltinStyle {
    pub(crate) id: StyleId,
    /// The text of its `theme.toml`.
    descriptor: &'static str,
    /// The text object its descriptor names (`texts.as2.json` beside it).
    texts: &'static str,
    build: fn() -> Style,
}

/// How many styles are built in.
pub(crate) const COUNT: usize = 5;

/// The built-in styles in their fixed order.
pub(crate) const BUILTINS: [BuiltinStyle; COUNT] = [
    BuiltinStyle {
        id: StyleId::Admin,
        descriptor: include_str!("../themes/styles/admin/theme.toml"),
        texts: include_str!("../themes/styles/admin/texts.as2.json"),
        build: admin,
    },
    BuiltinStyle {
        id: StyleId::Simple,
        descriptor: include_str!("../themes/styles/simple/theme.toml"),
        texts: include_str!("../themes/styles/simple/texts.as2.json"),
        build: styles::simple::build,
    },
    BuiltinStyle {
        id: StyleId::Apple,
        descriptor: include_str!("../themes/styles/apple/theme.toml"),
        texts: include_str!("../themes/styles/apple/texts.as2.json"),
        build: styles::apple::build,
    },
    BuiltinStyle {
        id: StyleId::Windows,
        descriptor: include_str!("../themes/styles/windows/theme.toml"),
        texts: include_str!("../themes/styles/windows/texts.as2.json"),
        build: styles::windows::build,
    },
    BuiltinStyle {
        id: StyleId::Craft,
        descriptor: include_str!("../themes/styles/craft/theme.toml"),
        texts: include_str!("../themes/styles/craft/texts.as2.json"),
        build: styles::craft::build,
    },
];

/// Admin is the one whose rules are CSS files already.
fn admin() -> Style {
    crate::theme_css::read_from(
        &crate::theme_builtin::builtin_registry(),
        name(StyleId::Admin),
        None,
    )
    .expect("the built-in theme file admin.css reads")
}

fn at(id: StyleId) -> usize {
    BUILTINS
        .iter()
        .position(|b| b.id == id)
        .expect("every StyleId has its row")
}

/// The name of this style, read from its descriptor.
pub(crate) fn name(id: StyleId) -> &'static str {
    static NAMES: OnceLock<[String; COUNT]> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        BUILTINS.map(|b| {
            let read = b.descriptor.parse::<toml::Table>().ok();
            read.and_then(|t| t.get("id")?.as_str().map(str::to_owned))
                .expect("the descriptor of a built-in style names its id")
        })
    });
    &names[at(id)]
}

/// Puts the names of the built-in styles (`style.<name>`, the `text` of their descriptors) into `set`.
///
/// # Errors
/// [`TextsError`]: a name is in `set` already.
pub fn add_style_texts(set: &mut CommonTexts) -> Result<(), TextsError> {
    BUILTINS
        .iter()
        .try_for_each(|b| add_texts(set, b.texts, &Templates))
}

/// The built style.
pub(crate) fn built(id: StyleId) -> &'static Style {
    static ALL: OnceLock<[Style; COUNT]> = OnceLock::new();
    &ALL.get_or_init(|| BUILTINS.map(|b| (b.build)()))[at(id)]
}
