//! Item 139 RED stubs for the shared mask.
pub const MASK: &str = "[masked]";

pub fn mask(text: &str, _secrets: &[String]) -> String {
    text.to_owned()
}

pub fn secret_name(_name: &str) -> bool {
    false
}
