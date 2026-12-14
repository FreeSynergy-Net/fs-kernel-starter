//! The old names of a program's frontends: a stored choice of a frontend that was folded into another (`calendar-week` into `calendar`)
//! still finds its way. The rows are data of the program's `scaffold.toml` (`[[frontend-alias]]` with `from` and `to`), never code.
//!
//! Pattern: Value (a lookup of old name to current name, read once from the package).

/// One `[[frontend-alias]]` row: the old id and the id that took its place.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Alias {
    from: String,
    to: String,
}

/// The aliases of one package. One hop only: the target of a row is a frontend of the package, never another alias.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrontendAliases(Vec<Alias>);

impl FrontendAliases {
    /// The aliases of the `[[frontend-alias]]` table of a `scaffold.toml`; none when the table is not there.
    ///
    /// # Errors
    /// `frontend-alias-incomplete` when the table is no list or a row has no text `from` or `to`; `frontend-alias-repeated` when an
    /// old id is named twice (which row wins must never be a guess).
    pub fn from_rows(rows: Option<&toml::Value>) -> Result<Self, &'static str> {
        let Some(rows) = rows else {
            return Ok(Self::default());
        };
        let list = rows.as_array().ok_or("frontend-alias-incomplete")?;
        let mut all: Vec<Alias> = Vec::with_capacity(list.len());
        for row in list {
            let text = |key: &str| row.get(key).and_then(toml::Value::as_str);
            let (Some(from), Some(to)) = (text("from"), text("to")) else {
                return Err("frontend-alias-incomplete");
            };
            if all.iter().any(|a| a.from == from) {
                return Err("frontend-alias-repeated");
            }
            all.push(Alias {
                from: from.to_owned(),
                to: to.to_owned(),
            });
        }
        Ok(Self(all))
    }

    /// The old ids the rows name, in the order of the file.
    pub fn olds(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|a| a.from.as_str())
    }

    /// The id that took the place of `old`, if the package says so.
    #[must_use]
    pub fn current(&self, old: &str) -> Option<&str> {
        self.0.iter().find(|a| a.from == old).map(|a| a.to.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> toml::Value {
        let doc: toml::Table = text.parse().expect("toml");
        doc["frontend-alias"].clone()
    }

    #[test]
    fn a_row_names_the_current_id_of_an_old_one() {
        let rows = rows("[[frontend-alias]]\nfrom = \"calendar-week\"\nto = \"calendar\"\n");
        let aliases = FrontendAliases::from_rows(Some(&rows)).expect("read");
        assert_eq!(aliases.current("calendar-week"), Some("calendar"));
        assert_eq!(
            aliases.current("calendar"),
            None,
            "no second hop, no reverse"
        );
    }

    #[test]
    fn no_table_means_no_aliases() {
        assert_eq!(
            FrontendAliases::from_rows(None),
            Ok(FrontendAliases::default())
        );
    }

    #[test]
    fn an_incomplete_or_repeated_row_is_refused_not_guessed() {
        let half = rows("[[frontend-alias]]\nfrom = \"a\"\n");
        assert_eq!(
            FrontendAliases::from_rows(Some(&half)),
            Err("frontend-alias-incomplete")
        );
        let twice = rows(
            "[[frontend-alias]]\nfrom = \"a\"\nto = \"b\"\n[[frontend-alias]]\nfrom = \"a\"\nto = \"c\"\n",
        );
        assert_eq!(
            FrontendAliases::from_rows(Some(&twice)),
            Err("frontend-alias-repeated")
        );
        let not_a_list = toml::Value::String("x".into());
        assert_eq!(
            FrontendAliases::from_rows(Some(&not_a_list)),
            Err("frontend-alias-incomplete")
        );
    }
}
