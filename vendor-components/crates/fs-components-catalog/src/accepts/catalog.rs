//! The catalog: every block of the contract with its slots, from `contract.toml` and the block files.
//!
//! The files of this tag are exported as `CONTRACT` and `BLOCK_FILES` (crate `fs-components-contract`), so the host
//! and the contract can never disagree about the version; [`BlockCatalog::read`] takes the texts so that tests and the probe
//! can feed their own.
//!
//! Pattern: Builder + Registry (name → [`BlockSpec`]).

use std::collections::BTreeMap;

use toml::Table;

use super::codes::{AcceptsCode, keys};
use super::forms::FormRef;
use super::layout::{Empty, PlaceSpec, Sizing, UserAct};
use super::mark::MarkRule;
use super::parse::read_blocks_in;
use super::renders::Renders;
use super::reports::Report;
use super::slot::Slot;
use super::vocab::Vocabulary;
use fs_types::KindKey;
use fs_types::coded::Coded;
use semver::Version;

/// The block contract version that carries `accepts` and `renders` (0.2 has neither, 0.3 only `accepts`; 0.5 names the gesture slots by the triggers, 0.6 drops the variants `color-0` to `color-5` of `calendar-grid`, 0.7 adds the place option `view.day-start` and the block key `empty = "keep"` of `calendar-grid`): three parts, read as
/// a `semver::Version` (VERSION-EINE-QUELLE), never compared as text.
pub const CONTRACT_VERSION: &str = "0.19.0";

/// The same version as a `semver::Version`; `CONTRACT_VERSION` is its text (a test holds them together).
const WANT: Version = Version::new(0, 19, 0);

/// One block and the slots it accepts (`[]` for a frame without data).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockSpec {
    /// The block name of the contract (`board`, `form-field` …).
    pub name: String,
    /// Its slots, in file order.
    pub accepts: Vec<Slot>,
    /// What it draws (block contract 0.4, key `renders`); `None` for a block that is no field component.
    pub renders: Option<Renders>,
    /// What its component tells the page (key `reports`, since 0.17); empty = nothing.
    pub reports: Vec<Report>,
    /// What it does with the channel `mark` (key `mark`, since 0.18); not said = a source that fills it is refused.
    pub mark: MarkRule,
    /// The views its component can draw (key `views`); empty = it has none.
    pub views: Vec<KindKey>,
    /// The capabilities its component declares (key `has`, words of the fields of `Capabilities`); empty = none said.
    pub has: Vec<KindKey>,
    /// The forms it draws (block contract 0.4, key `forms`); empty for a block that draws no whole form.
    pub forms: Vec<FormRef>,
    /// The widget or crate of `fs-components` that draws the block (key `widget` of the block file, e.g. `FieldCard` or
    /// `fs-components-kanban`); `None` for a frame, a state or a block the contract gives no widget (a host draws those itself
    /// or says "not built"). The one place a host learns which block has a component: it holds no list of its own.
    pub widget: Option<String>,
    /// The places of a frame (A5, key `places`); empty for a block that holds nothing.
    pub places: Vec<PlaceSpec>,
    /// What the person may do with it (key `user`).
    pub user: Vec<UserAct>,
    /// How it is sized (key `sizing`); `None` = not said.
    pub sizing: Option<Sizing>,
    /// What it does with no records (key `empty`, since 0.7); `None` = not said: the `empty-state` of the frame replaces the block.
    pub empty: Option<Empty>,
    /// Attributes it reports (key `reads`), a subset of the vocabulary.
    pub reads: Vec<String>,
    /// Attributes a layout may set (key `sets`), a subset of the vocabulary.
    pub sets: Vec<String>,
    /// Starting values of attributes in `sets` (key `defaults`).
    pub defaults: BTreeMap<String, String>,
}

impl BlockSpec {
    /// The slot with this name.
    #[must_use]
    pub fn slot(&self, name: &str) -> Option<&Slot> {
        self.accepts.iter().find(|s| s.name == name)
    }

    /// Whether its component reports the record the reader chose to the page scope.
    #[must_use]
    pub fn reports_choice(&self) -> bool {
        self.reports.contains(&Report::Choice)
    }
}

/// All blocks of one contract version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockCatalog {
    blocks: BTreeMap<String, BlockSpec>,
    vocabulary: Vocabulary,
}

impl BlockCatalog {
    /// Reads `contract.toml` (only `[contract] version`) and the block files `(name, text)`, in the order given (the
    /// contract reads them in file name order).
    ///
    /// # Errors
    /// Every problem: `contract-version`, `file-invalid`, `block-twice` and those of [`read_blocks_in`].
    pub fn read(
        contract_toml: &str,
        files: &[(&str, &str)],
    ) -> Result<Self, Vec<Coded<AcceptsCode>>> {
        let mut problems = Vec::new();
        match contract_version(contract_toml) {
            Some(v) if Version::parse(&v).is_ok_and(|found| found == WANT) => {}
            Some(v) => problems.push(
                Coded::new(AcceptsCode::ContractVersion)
                    .with_text(keys::FOUND, v)
                    .with_text(keys::WANT, CONTRACT_VERSION),
            ),
            None => problems.push(
                Coded::new(AcceptsCode::FileInvalid)
                    .with_text(keys::FILE, "contract.toml")
                    .with_text(keys::FIELD, "version"),
            ),
        }
        let vocabulary = Vocabulary::read(contract_toml).unwrap_or_else(|| {
            problems.push(
                Coded::new(AcceptsCode::FileInvalid)
                    .with_text(keys::FILE, "contract.toml")
                    .with_text(keys::FIELD, "vocabulary"),
            );
            Vocabulary::default()
        });
        let mut blocks: BTreeMap<String, BlockSpec> = BTreeMap::new();
        for (file, text) in files {
            match read_blocks_in(file, text, &vocabulary) {
                Err(mut list) => problems.append(&mut list),
                Ok(specs) => {
                    for spec in specs {
                        if blocks.contains_key(&spec.name) {
                            problems.push(
                                Coded::new(AcceptsCode::BlockTwice)
                                    .with_text(keys::BLOCK, spec.name.as_str())
                                    .with_text(keys::FILE, *file),
                            );
                        } else {
                            blocks.insert(spec.name.clone(), spec);
                        }
                    }
                }
            }
        }
        problems.extend(super::choose::twice(blocks.values()));
        if problems.is_empty() {
            Ok(Self { blocks, vocabulary })
        } else {
            Err(problems)
        }
    }

    /// The block with this name.
    #[must_use]
    pub fn block(&self, name: &str) -> Option<&BlockSpec> {
        self.blocks.get(name)
    }

    /// The block, or `block-unknown`.
    ///
    /// # Errors
    /// `block-unknown` with the name.
    pub fn need(&self, name: &str) -> Result<&BlockSpec, Coded<AcceptsCode>> {
        self.block(name)
            .ok_or_else(|| Coded::new(AcceptsCode::BlockUnknown).with_text(keys::BLOCK, name))
    }

    /// The word lists of `contract.toml` `[vocabulary]` (states, reads, sets).
    #[must_use]
    pub fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }

    /// How many blocks.
    #[must_use]
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The blocks in name order.
    pub fn iter(&self) -> impl Iterator<Item = &BlockSpec> {
        self.blocks.values()
    }
}

/// `[contract] version` of `contract.toml`.
fn contract_version(text: &str) -> Option<String> {
    let table: Table = text.parse().ok()?;
    Some(
        table
            .get("contract")?
            .as_table()?
            .get("version")?
            .as_str()?
            .to_owned(),
    )
}
