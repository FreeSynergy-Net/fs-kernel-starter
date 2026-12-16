//! Pictures of what the people manager lacked: the list of `rows` and the page of `single-record` with an AI account marked beside its
//! name and a phone number on its card, light and dark. Blinc keeps one theme per process, so each picture is drawn by this test binary
//! started again with `FS_RENDER_SCHEME` set. `FS_COMP_SHOTS` names the folder, else the target folder of cargo.
//!
//! Mutants (each must turn a test red):
//! - the list or the page draws no mark -> `an_ai_account_is_marked_in_the_list_and_on_its_page`
//! - the table draws no mark                                             -> `the_table_marks_the_ai_account_too`
//! - the card draws its built-in symbol instead of asking the theme by name -> `the_phone_card_takes_the_phone_icon_of_the_theme`

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::{Asks, MenuLine};
use fs_components_core::states::Load;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use fs_components_widgets::detail_page::form_view::{FIELDS, View as PageView};
use fs_components_widgets::grid::form_view::View as ListView;
use fs_components_widgets::table::form_view::View as TableView;
use fs_components_widgets::toolbar::form_view::View as BarView;
use fs_components_widgets::{IconTheme, set_icon_theme};
use fs_components_words::Locale;

const SIZE: (u32, u32) = (900, 520);

fn channel(name: &str, field: &str, block: &str, label: &str) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: vec![FieldInfo::new(field, block).labelled(label)],
        choices: Vec::new(),
    }
}

fn input(form: &str, channels: Vec<ChannelInfo>, rows: Vec<FormRow>) -> FormInput {
    FormInput {
        form: form.to_owned(),
        rows,
        channels,
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn list(mark: bool) -> FormInput {
    let person = |key: &str, name: &str, phone: &str| {
        FormRow::of(key, &[("label", name)]).with_values("columns", &[("phones", phone)])
    };
    let helper = person("helper", "Helper", "");
    let helper = if mark {
        helper.with_values("mark", &[("kind", "core.ai")])
    } else {
        helper
    };
    input(
        "rows@1.0.0",
        vec![channel("columns", "phones", "field-phone", "person.phones")],
        vec![person("amara", "Amara Okafor", "+234 1 555 0142"), helper],
    )
}

fn page(mark: bool) -> FormInput {
    let row = FormRow::of(
        "helper",
        &[("label", "Helper"), ("summary", "Answers questions")],
    )
    .with_values(FIELDS, &[("phones", "+49 30 5550100")]);
    let row = if mark {
        row.with_values("mark", &[("kind", "core.ai")])
    } else {
        row
    };
    input(
        "single-record@1.2.0",
        vec![channel(FIELDS, "phones", "field-phone", "person.phones")],
        vec![row],
    )
}

/// A host with the two buttons of a manager: add, and edit locked while nothing is chosen.
struct Buttons;

impl FormWrite for Buttons {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("locked"))
    }

    fn menu_lines(&self, _: Option<&str>) -> Vec<MenuLine> {
        let line = |entry: &str, label: &str| {
            let mut line = MenuLine::plain(entry.to_owned()).asking(Asks::Fields);
            label.clone_into(&mut line.label);
            line
        };
        vec![
            line("person.create", "Add person"),
            line("person.update", "Edit").locked(WriteRefused::new("nothing-chosen")),
        ]
    }
}

fn ctx(data: FormInput) -> DrawCtx {
    DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(|k: &str| match k {
            "person.phones" => "Phone".to_owned(),
            "channel.label" => "Name".to_owned(),
            other => other.to_owned(),
        }),
        Locale::english(),
        Arc::new(Buttons),
        Arc::new(move || data.clone()),
    )
}

/// Choose an icon theme (freedesktop) beside `picture` whose `call-start` is a filled square.
fn theme_with_its_own_phone(picture: &std::path::Path) {
    let base = picture.with_extension("icons");
    let actions = base.join("probe/actions");
    std::fs::create_dir_all(&actions).unwrap();
    std::fs::write(
        base.join("probe/index.theme"),
        "[Icon Theme]\nName=probe\nComment=probe\nDirectories=actions\n[actions]\nSize=20\nType=Scalable\nMinSize=8\nMaxSize=64\n",
    )
    .unwrap();
    std::fs::write(
        actions.join("call-start.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2 2h20v20H2z" fill="currentColor"/></svg>"#,
    )
    .unwrap();
    let theme = IconTheme::open(&[base], "probe").expect("the probe theme opens");
    set_icon_theme(Some(theme));
}

fn draw_scene(scene: &str, path: &std::path::Path) -> Result<(), RenderError> {
    let (w, h) = SIZE;
    let canvas = Canvas::new(w, h, fs_components_workbenches::styles()).with_window_styles();
    let mark = !scene.ends_with("plain");
    let table = scene.starts_with("table");
    if scene == "themed" {
        theme_with_its_own_phone(path);
    }
    draw_to_png(
        &canvas,
        move |w, h| {
            let (left, right) = (list(mark), page(mark));
            let bar = BarView.mount(left.clone(), ctx(left.clone()));
            let list: &dyn BlincFormView = if table { &TableView } else { &ListView };
            let rows = list.mount(left.clone(), ctx(left));
            let sheet = PageView.mount(right.clone(), ctx(right));
            blinc_layout::div::div()
                .w(w)
                .h(h)
                .flex_row()
                .bg(blinc_theme::ThemeState::get().color(blinc_theme::ColorToken::Background))
                .child(
                    blinc_layout::div::div()
                        .w(w * 0.5)
                        .flex_col()
                        .child(bar.build(w * 0.5, h))
                        .child(rows.build(w * 0.5, h)),
                )
                .child(sheet.build(w * 0.5, h))
        },
        || {},
        path,
    )
}

/// The child: draws the scene named by `FS_PB_SCENE` into `FS_PB_FILE`; without them it does nothing.
#[test]
fn child_draws_one_scene() {
    let (Some(scene), Some(file)) = (
        std::env::var_os("FS_PB_SCENE"),
        std::env::var_os("FS_PB_FILE"),
    ) else {
        return;
    };
    match draw_scene(&scene.to_string_lossy(), &PathBuf::from(file)) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => other.unwrap(),
    }
}

/// `owner` keeps the files of two tests apart (they run at the same time).
fn picture(owner: &str, scene: &str, scheme: &str) -> Option<image::RgbaImage> {
    let dir = std::env::var_os("FS_COMP_SHOTS")
        .map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{owner}-{scene}-{scheme}.png"));
    let _ = std::fs::remove_file(&file);
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_draws_one_scene", "--nocapture"])
        .env("FS_RENDER_SCHEME", scheme)
        .env("FS_PB_SCENE", scene)
        .env("FS_PB_FILE", &file)
        .status()
        .unwrap();
    assert!(status.success(), "{scene} {scheme}: the child failed");
    file.exists()
        .then(|| image::open(&file).unwrap().to_rgba8())
}

/// How many pixels differ in the half `from..to` of the width.
fn differing(a: &image::RgbaImage, b: &image::RgbaImage, from: u32, to: u32) -> usize {
    (0..a.height())
        .flat_map(|y| (from..to).map(move |x| (x, y)))
        .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
        .count()
}

#[test]
fn an_ai_account_is_marked_in_the_list_and_on_its_page() {
    let Some(marked) = picture("people", "marked", "light") else {
        eprintln!("skipped: no graphics");
        return;
    };
    let plain = picture("people", "plain", "light").unwrap();
    let _ = picture("people", "marked", "dark");
    let half = marked.width() / 2;
    assert!(
        differing(&marked, &plain, 0, half) > 200,
        "no mark in the list"
    );
    assert!(
        differing(&marked, &plain, half, marked.width()) > 200,
        "no mark on the page"
    );
}

#[test]
fn the_phone_card_takes_the_phone_icon_of_the_theme() {
    let Some(themed) = picture("theme", "themed", "light") else {
        eprintln!("skipped: no graphics");
        return;
    };
    let built_in = picture("theme", "marked", "light").unwrap();
    let half = themed.width() / 2;
    assert!(
        differing(&themed, &built_in, half, themed.width()) > 40,
        "the theme's call-start is not on the card"
    );
}

#[test]
fn the_table_marks_the_ai_account_too() {
    let Some(marked) = picture("table", "table-marked", "light") else {
        eprintln!("skipped: no graphics");
        return;
    };
    let plain = picture("table", "table-plain", "light").unwrap();
    assert!(
        differing(&marked, &plain, 0, marked.width() / 2) > 200,
        "no mark in the table"
    );
}
