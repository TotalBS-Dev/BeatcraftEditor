use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;
use fluent_templates::{static_loader, Loader, LanguageIdentifier};
use fluent_templates::fluent_bundle::FluentValue;
use parking_lot::RwLock;

static_loader! {
    static LOCALES = {
        locales: "src/assets/locales",
        fallback_language: "en-US",
    };
}

#[derive(Default)]
pub struct Language {
    current: RwLock<LanguageIdentifier>,
}

pub static LANG: LazyLock<Language> = LazyLock::new(|| Language::default());

impl Language {
    pub fn get(&self, key: &str) -> String {
        let id = self.current.read();
        LOCALES.lookup(
            &*id,
            key,
        )
    }

    pub fn get_with_args<'a, H>(
        &self,
        key: &str,
        args: H,
    ) -> String
    where
        HashMap<Cow<'static, str>, FluentValue<'a>>: From<H>,
    {
        let id = self.current.read();
        let args = HashMap::from(args);
        LOCALES.lookup_with_args(&*id, key, &args)
    }
    
    pub fn get_locale(&self) -> String {
        let id = self.current.read();
        id.to_string()
    }
    
    pub fn set_locale(&self, locale: LanguageIdentifier) {
        *self.current.write() = locale;
    }

}

