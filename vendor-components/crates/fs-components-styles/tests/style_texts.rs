//! Every built-in style brings the text its descriptor names, in English and German.

use fs_components_styles::{StyleId, add_style_texts};
use fs_components_words::{Common, CommonTexts, Readable};
use fs_types::{BasicValue, CommonSets, Language, LanguageChain, ObjectName, Surroundings, Used};

#[test]
fn every_style_has_its_name_in_both_languages() {
    for language in ["en", "de"] {
        let mut set = CommonTexts::default();
        add_style_texts(&mut set).unwrap();
        let chain = LanguageChain::new(vec![Language::parse(language).unwrap()]);
        let around = Surroundings::new(chain, CommonSets::default().with(set));
        for id in StyleId::ALL {
            let name = ObjectName::parse(&format!("style.{}", id.name())).unwrap();
            let shown = Common::new(name).read(&around);
            assert!(
                matches!(shown.used(), Used::Exact(_)),
                "{language} {}",
                id.name()
            );
        }
    }
}
