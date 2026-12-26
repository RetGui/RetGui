use icu_locale_core::Locale;

pub fn get_locale_string() -> Option<String> {
    sys_locale::get_locale()
}

pub fn get_locale_string_or_default() -> String {
    get_locale_string().unwrap_or(String::from("en-US"))
}

pub fn get_locale_or_default() -> Locale {
    parse_locale_or_default(&get_locale_string_or_default())
}

fn parse_locale_or_default(name: &str) -> Locale {
    // POSIX locales such as C do not have a valid BCP 47 language subtag.
    Locale::try_from_str(name).unwrap_or(icu_locale_core::locale!("en-US"))
}

#[cfg(test)]
mod tests {
    use super::parse_locale_or_default;
    use icu_locale_core::locale;

    #[test]
    fn accepts_language_tags_and_falls_back_for_the_c_locale() {
        assert_eq!(parse_locale_or_default("fr-CA"), locale!("fr-CA"));
        assert_eq!(parse_locale_or_default("C"), locale!("en-US"));
        assert_eq!(parse_locale_or_default("C.UTF-8"), locale!("en-US"));
    }
}
