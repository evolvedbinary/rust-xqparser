use crate::xmlspec::XmlSpecification;

/// Determines if the codepoint is a valid NCName starting character
/// as defined by https://www.w3.org/TR/REC-xml-names/#NT-NCName
pub fn is_nc_name_start_char(xmlSpec: &impl XmlSpecification, codepoint: u32) -> bool {
    xmlSpec.is_name_start_char(codepoint) && codepoint != ':' as u32
}

/// Determines if the codepoint is a valid non-starting character character with an NCName
/// as defined by https://www.w3.org/TR/REC-xml-names/#NT-NCName
pub fn is_nc_name_char(xmlSpec: &impl XmlSpecification, codepoint: u32) -> bool {
    xmlSpec.is_name_char(codepoint) && codepoint != ':' as u32
}