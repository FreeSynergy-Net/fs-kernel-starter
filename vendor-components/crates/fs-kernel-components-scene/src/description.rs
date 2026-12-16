//! Pattern: Value Object – what a program writes about one `scene` block: what it shows (a root object and how deep, or the
//! records of a scope) and which signal becomes which command. Data only.
//!
//! ```toml
//! [scene]
//! kind = "Board"
//! root = "board-1"
//! depth = 2
//!
//! [[scene.on]]
//! signal = "scene.picked"
//! of = "Piece"
//! activity = "Update"
//! command = "piece.select"
//! ```
//! A block without a root shows the records of a scope side by side:
//! ```toml
//! [scene]
//! kind = "Person"
//! scope = "group-1"
//! ```
//! Other tables of the same file (menus, head-up display) belong to other components and are left alone.

use std::fmt;

use fs_interfaces::object::{CommandKey, KindName};
use fs_kernel_scene_stage::OnSignal;
use fs_types::contract_name::CheckedName;
use serde::Deserialize;

/// One `scene` block of a form description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneDescription {
    /// Kind of the root object, or of the records of the scope.
    pub kind: KindName,
    /// What is shown.
    pub subject: Subject,
    /// Which signal becomes which command.
    pub on_signal: Vec<OnSignal>,
}

/// What a `scene` block shows: the two reads of the contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    /// An object and what hangs below it.
    Tree {
        /// Identity of the root object.
        root: String,
        /// Levels below the root.
        depth: u32,
    },
    /// The records of a scope, none below another.
    Set {
        /// The scope of the page.
        scope: String,
    },
}

/// The description cannot be read; the text is the reader's, for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionError(pub String);

impl fmt::Display for DescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "scene description: {}", self.0)
    }
}

impl std::error::Error for DescriptionError {}

#[derive(Deserialize)]
struct File {
    scene: Block,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    kind: String,
    root: Option<String>,
    scope: Option<String>,
    depth: Option<u32>,
    #[serde(default)]
    on: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    signal: String,
    of: String,
    activity: String,
    command: String,
}

/// Parse once at the edge: a kind word that names no object is refused with the word named.
fn parse_kind(text: &str) -> Result<KindName, DescriptionError> {
    KindName::parse(text).map_err(|e| DescriptionError(format!("kind `{text}`: {e}")))
}

impl SceneDescription {
    /// Read the table `scene` of a description.
    ///
    /// # Errors
    /// [`DescriptionError`] if the text is no TOML, has no table `scene`, the table has an unknown or missing key, or it does
    /// not name exactly one of `root` and `scope` (`depth` goes with `root` only).
    pub fn read(text: &str) -> Result<Self, DescriptionError> {
        let file: File = toml::from_str(text).map_err(|e| DescriptionError(e.to_string()))?;
        let block = file.scene;
        let subject = match (block.root, block.scope, block.depth) {
            (Some(root), None, depth) => Subject::Tree {
                root,
                depth: depth.unwrap_or_default(),
            },
            (None, Some(scope), None) => Subject::Set { scope },
            _ => {
                return Err(DescriptionError(
                    "name either `root` (with `depth`) or `scope`".into(),
                ));
            }
        };
        let kind = parse_kind(&block.kind)?;
        let on_signal = block
            .on
            .into_iter()
            .map(|line| {
                Ok(OnSignal {
                    signal: line.signal,
                    of: parse_kind(&line.of)?,
                    activity: line.activity,
                    command: CommandKey::parse(&line.command).map_err(|e| {
                        DescriptionError(format!("command `{}`: {e}", line.command))
                    })?,
                })
            })
            .collect::<Result<Vec<_>, DescriptionError>>()?;
        Ok(Self {
            kind,
            subject,
            on_signal,
        })
    }
}
