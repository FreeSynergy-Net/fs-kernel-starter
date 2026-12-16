//! The scale of a window follows `fs.look.compact` and `fs.look.zoom`: every declared value is taken by `ScaleFollows` and changes the
//! sizes of the tokens, the defaults leave them as the style made them, a value out of the bounds or of another kind changes
//! nothing, the program's value beats the general one and deleting it falls back.
//!
//! One test body: the theme and the scale are process wide. The catalog and the reader are held together here (like `look_declared`).

use std::sync::Arc;

use blinc_theme::{SpacingToken, ThemeState};
use fs_components_render::{Scale, ScaleFollows, current_scale, set_style, use_scale};
use fs_components_styles::StyleId;
use fs_settings::{
    COMPACT, Catalog, Declares, Kind, MemoryStore, NoSystem, Place, ProgramName, Raw, Scope,
    Settings, SettingsStore, ShellSettings, Value, ZOOM,
};

fn sizes() -> (f32, f32) {
    let theme = ThemeState::get();
    (
        theme.typography().text_base,
        theme.spacing_value(SpacingToken::Space4),
    )
}

fn write(store: &MemoryStore, scope: &Scope, which: (&str, &str), raw: Option<&Raw>) {
    let key = ShellSettings::key(which).expect("key");
    store
        .write(scope, Place::Profile, 0, &key, raw)
        .expect("written");
}

#[test]
fn compact_and_zoom_scale_the_tokens_and_follow_their_layers() {
    let shell = ShellSettings::new(vec![], "admin".to_owned(), vec![], "standard".to_owned());
    let declared = shell.declarations().expect("declarations");

    // the catalog and the reader are one thing: the reader takes its bounds from the declaration, the defaults are "unchanged"
    let find = |which| {
        let key = ShellSettings::key(which).expect("key");
        declared
            .iter()
            .find(|d| d.key == key)
            .expect("declared")
            .clone()
    };
    let (compact, zoom) = (find(COMPACT), find(ZOOM));
    assert_eq!(compact.kind, Kind::Flag);
    assert_eq!(compact.default, Value::Flag(false));
    let Kind::Whole { min, max } = Kind::from(&zoom.kind) else {
        panic!("fs.look.zoom is a range");
    };
    assert_eq!(zoom.default, Value::Whole(100));

    use_scale(Scale::UNCHANGED);
    set_style(StyleId::Admin, false, "");
    let own = sizes();
    let follows = Arc::new(ScaleFollows::new("", Some(zoom.kind.clone())));

    // defaults: nothing changes, the pictures stay
    assert!(!follows.apply("fs.look.compact", &Value::Flag(false)));
    assert!(!follows.apply("fs.look.zoom", &Value::Whole(100)));
    assert_eq!(sizes(), own);

    // compact: denser spacing, text as it was
    assert!(follows.apply("fs.look.compact", &Value::Flag(true)));
    let dense = sizes();
    assert!(dense.1 < own.1, "compact: closer spacing");
    assert!(
        (dense.0 - own.0).abs() < f32::EPSILON,
        "compact leaves the text"
    );

    // zoom: text and spacing, both inputs in one scale
    assert!(follows.apply("fs.look.zoom", &Value::Whole(200)));
    let big = sizes();
    assert!((big.0 - own.0 * 2.0).abs() < 0.01, "zoom doubles the text");
    assert!(big.1 > own.1, "zoom times compact: {big:?} against {own:?}");

    // not ours / out of the bounds / another kind: nothing changes
    for (key, value) in [
        ("fs.look.zoom", Value::Whole(max + 1)),
        ("fs.look.zoom", Value::Whole(min - 1)),
        ("fs.look.zoom", Value::Whole(-5)),
        ("fs.look.zoom", Value::Flag(true)),
        ("fs.look.compact", Value::Whole(1)),
        ("fs.shell.language", Value::Flag(true)),
    ] {
        assert!(
            !follows.apply(key, &value),
            "{key} = {value:?} changes nothing"
        );
    }
    assert_eq!(sizes(), big);

    // a program that does not declare the zoom follows none
    assert!(!ScaleFollows::new("", None).apply("fs.look.zoom", &Value::Whole(120)));
    // every value of the declared range is taken (the bounds themselves too)
    for n in [min, max] {
        assert!(follows.apply("fs.look.zoom", &Value::Whole(n)));
    }

    // layers: the program's value beats the general one, deleting it falls back; the observer is told the effective value
    follows.apply("fs.look.zoom", &Value::Whole(100));
    follows.apply("fs.look.compact", &Value::Flag(false));
    assert_eq!(current_scale(), Scale::UNCHANGED);
    let store = MemoryStore::default();
    let program = ProgramName::new("tasks").expect("program");
    let settings = Settings::open(
        program.clone(),
        Catalog::of(declared).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    settings.observe(follows);
    let own_layer = Scope::Program(program);
    write(&store, &Scope::General, ZOOM, Some(&Raw::Int(150)));
    settings.refresh();
    let general = sizes();
    assert!((general.0 - own.0 * 1.5).abs() < 0.01, "the general zoom");
    write(&store, &own_layer, ZOOM, Some(&Raw::Int(200)));
    settings.refresh();
    assert!(
        (sizes().0 - own.0 * 2.0).abs() < 0.01,
        "the program's zoom beats it"
    );
    write(&store, &own_layer, ZOOM, None);
    settings.refresh();
    assert_eq!(sizes(), general, "deleted: back to the general value");

    use_scale(Scale::UNCHANGED);
    set_style(StyleId::Admin, false, "");
}
