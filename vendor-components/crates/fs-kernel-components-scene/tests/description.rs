//! The form description of a `scene` block, and the block in the contract.

use fs_components_catalog::BlockCatalog;
use fs_kernel_components_scene::{SceneDescription, Subject};
use fs_types::contract_name::CheckedName;

#[test]
fn the_description_reads_and_leaves_other_tables_alone() {
    let read = SceneDescription::read(include_str!("data/cube.toml")).expect("reads");
    assert_eq!(read.kind.as_str(), "Board");
    assert_eq!(
        read.subject,
        Subject::Tree {
            root: "board-1".into(),
            depth: 1
        }
    );
    assert_eq!(read.on_signal[0].command.as_str(), "piece.select");
    assert!(SceneDescription::read("[scene]\nkind=\"A\"\nroot=\"b\"\ncolor=\"x\"").is_err());
    assert!(SceneDescription::read("[menu]").is_err());
}

#[test]
fn the_block_scene_names_its_form() {
    let catalog = BlockCatalog::read(
        include_str!("../../../contract/contract.toml"),
        &[
            (
                "frames.toml",
                include_str!("../../../contract/blocks/frames.toml"),
            ),
            (
                "general.toml",
                include_str!("../../../contract/blocks/general.toml"),
            ),
            (
                "programs.toml",
                include_str!("../../../contract/blocks/programs.toml"),
            ),
            (
                "widgets.toml",
                include_str!("../../../contract/blocks/widgets.toml"),
            ),
        ],
    )
    .expect("the contract reads");
    let block = catalog.block("scene").expect("block scene");
    let forms: Vec<String> = block.forms.iter().map(ToString::to_string).collect();
    assert_eq!(forms, ["scene@^1.0.0"]);
}
