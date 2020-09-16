use crate::xmlspec::XmlSpecification;

/// Determines if the codepoint is a valid NCName starting character
/// as defined by https://www.w3.org/TR/REC-xml-names/#NT-NCName
pub fn is_nc_name_start_char(xml_spec: &impl XmlSpecification, codepoint: u32) -> bool {
    xml_spec.is_name_start_char(codepoint) && codepoint != ':' as u32
}

/// Determines if the codepoint is a valid non-starting character character with an NCName
/// as defined by https://www.w3.org/TR/REC-xml-names/#NT-NCName
pub fn is_nc_name_char(xml_spec: &impl XmlSpecification, codepoint: u32) -> bool {
    xml_spec.is_name_char(codepoint) && codepoint != ':' as u32
}