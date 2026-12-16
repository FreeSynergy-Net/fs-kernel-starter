//! The one call of a program with its modules linked in: its composition root hands over the makers and nothing else. No module
//! process is started, so nothing is registered for services, updates or settings.
//!
//! Pattern: Facade over the registry of makers, [`LinkedModules`] and [`crate::run_as`].
//!
//! SECURITY: the seat is made once, in [`LinkedModules::new`], from the person who runs this process. Nothing here takes a seat,
//! an owner or a data folder from an argument or from a module.

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use fs_interfaces::object::Registry;
use fs_rpc::{Maker, default_data_dir};

use crate::sources::LinkedModules;
use crate::{Registered, run_as};

/// The provider id of the source of persons, the module that says who "me" is: a rule of every linked program, not of one.
const PERSONS_FROM: &str = "person";

/// The makers by their provider id, as the modules of this process.
fn composed(
    makers: Vec<Box<dyn Maker>>,
    places: impl Fn(&str) -> PathBuf + Send + 'static,
) -> io::Result<LinkedModules> {
    let mut registry: Registry<dyn Maker> = Registry::new();
    for maker in makers {
        registry
            .register(maker)
            .map_err(|_| io::Error::other("a module is listed twice"))?;
    }
    LinkedModules::new(PERSONS_FROM, places, registry)
}

/// Run this process as a program with `makers` linked in: the words and the program name are those of the process
/// ([`crate::run_as`]). The modules keep their data where their services keep it: `<data>/freesynergy/modules/<provider id>`.
/// The order of the list says nothing: the source of persons is made first, the rest follows from `Maker::needs`.
///
/// It is the one call of the program's `main` and is made before that program starts a thread: the variables of
/// [`crate::env_defaults`] are set here.
#[must_use = "the exit code is the result of the program"]
pub fn run_linked(makers: Vec<Box<dyn Maker>>) -> ExitCode {
    // SAFETY: the contract above (the one call of `main`, no thread yet; a maker is a plain value until `Maker::make`)
    unsafe { crate::env_defaults::apply() };
    let mut words = std::env::args_os();
    let called = words.next().unwrap_or_default();
    let args: Vec<String> = words.map(|w| w.to_string_lossy().into_owned()).collect();
    let linked = default_data_dir("modules")
        .ok_or_else(|| io::Error::other("no data folder"))
        .and_then(|data| composed(makers, move |key| data.join(key)));
    match linked {
        Ok(linked) => run_as(&Registered::default().linked(linked), &called, &args),
        Err(e) => {
            eprintln!("fs-starter: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use fs_interfaces::object::Keyed;
    use fs_rpc::{CatalogFile, Made, Start};

    use super::*;

    struct Named;

    impl Keyed for Named {
        fn key(&self) -> &'static str {
            "named"
        }
    }

    impl Maker for Named {
        fn needs(&self) -> &[&str] {
            &[]
        }
        fn catalog(&self) -> &'static [CatalogFile] {
            &[]
        }
        fn make(&self, _: Start) -> futures::future::LocalBoxFuture<'_, io::Result<Box<dyn Made>>> {
            Box::pin(async { Err(io::ErrorKind::Other.into()) })
        }
    }

    #[test]
    fn a_module_listed_twice_is_refused() {
        let no = composed(vec![Box::new(Named), Box::new(Named)], |key| key.into()).unwrap_err();
        assert!(no.to_string().contains("listed twice"), "{no}");
    }
}
