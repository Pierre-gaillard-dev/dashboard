//! Le nom sous lequel le compte connecté est montré.

/// Le nom donné par l'API. Une session ouverte avant que l'API ne le garde
/// n'en a pas : c'est alors le début de l'adresse, ou « Compte » tant que
/// l'adresse n'est pas lue.
pub fn shown_name(name: Option<&str>, email: Option<&str>) -> String {
    let name = name.map(str::trim).filter(|name| !name.is_empty());
    let local = email
        .and_then(|email| email.split('@').next())
        .map(str::trim)
        .filter(|local| !local.is_empty());
    name.or(local).unwrap_or("Compte").to_owned()
}

/// L'initiale de l'avatar.
pub fn initial(name: &str) -> String {
    name.chars().take(1).flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_shows_its_name_or_else_the_start_of_its_address() {
        assert_eq!(shown_name(Some("Ada"), Some("ada@example.com")), "Ada");
        assert_eq!(shown_name(None, Some("ada.l@example.com")), "ada.l");
        assert_eq!(shown_name(Some("  "), Some("ada@example.com")), "ada");
        assert_eq!(shown_name(None, None), "Compte");
        assert_eq!(initial("ada.l"), "A");
        assert_eq!(initial("Élise"), "É");
        assert_eq!(initial(""), "");
    }
}
