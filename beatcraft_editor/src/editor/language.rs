use crate::widgets::enum_selector::{EnumSelect, OptionContent};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;
use fluent_templates::{static_loader, Loader, LanguageIdentifier};
use fluent_templates::fluent_bundle::FluentValue;
use parking_lot::RwLock;


macro_rules! languages {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
            $(#[$meta2:meta])*
            $var:ident($display:literal, $locale:literal)
            ),*$(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(serde::Serialize, serde::Deserialize)]
        $vis enum $name {
            $(
            $(#[$meta2])*
            #[serde(rename = $locale)]
            $var,
            )*
        }

        impl $name {
            pub fn locale(&self) -> &'static str {
                match self {
                    $(
                    Self::$var => $locale,
                    )*
                }
            }

            pub fn display(&self) -> &'static str {
                match self {
                    $(
                    Self::$var => $display,
                    )*
                }
            }
        }

        impl EnumSelect for $name {
            const VARIANTS: &'static [Self] = &[
                $( Self::$var, )*
            ];

            fn content(self) -> OptionContent {
                OptionContent::Text(self.display().to_string())
            }
        }
    };
}


languages! {
    #[derive(Copy, Clone, Default, Debug, PartialEq, Eq, Hash)]
    pub enum Language {
        #[default]
        EnUS("American English", "en-US")
    }
}

impl Language {
    pub fn id(&self) -> LanguageIdentifier {
        self.locale().parse().unwrap()
    }
}


static_loader! {
    static LOCALES = {
        locales: "src/assets/locales",
        fallback_language: "en-US",
    };
}

#[derive(Default)]
pub struct Lang {
    current: RwLock<(Language, LanguageIdentifier)>,
}

pub static LANG: LazyLock<Lang> = LazyLock::new(|| Lang::default());

impl Lang {
    pub fn get(&self, key: &str) -> String {
        let id = self.current.read();
        LOCALES.lookup(
            &id.1,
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
        LOCALES.lookup_with_args(&id.1, key, &args)
    }
    
    pub fn get_locale(&self) -> Language {
        let id = self.current.read();
        id.0
    }
    
    pub fn set_locale(&self, locale: Language) {
        *self.current.write() = (locale, locale.id());
    }

}

