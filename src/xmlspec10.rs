use crate::xmlspec::XmlSpecification;

#[allow(non_camel_case_types)]
pub struct XmlSpecification_1_0 {}

impl XmlSpecification_1_0 {
    pub fn new() -> XmlSpecification_1_0 {
        XmlSpecification_1_0 {}
    }
}


/// Functions related to XML 1.0
/// https://www.w3.org/TR/xml
impl XmlSpecification for XmlSpecification_1_0 {

    /// Determines if the codepoint is a NameStartChar
    /// as defined by https://www.w3.org/TR/xml/#NT-NameStartChar
    fn is_name_start_char(&self, codepoint: u32) -> bool {

        //TODO(AR) could/should this be optimised with SIMD?

        ('a' as u32 <= codepoint && codepoint <= 'z' as u32)
                || ('A' as u32 <= codepoint && codepoint <= 'Z' as u32)
                || '_' as u32 == codepoint
                || (0xC0 <= codepoint && codepoint <= 0xD6)     // TODO(AR) maybe combine with two lines below: (0xC0 <= codepoint && codepoint <= 0x2FF && codepoint != 0xD7 && codepoint != 0xF7)
                || (0xD8 <= codepoint && codepoint <= 0xF6)
                || (0xF8 <= codepoint && codepoint <= 0x2FF)
                || codepoint == ':' as u32
                || (0x370 <= codepoint && codepoint <= 0x37D)   // TODO(AR) maybe combine with line below: (0x370 <= codepoint && codepoint <= 0x1FFF && codepoint != 0x37E)
                || (0x37F <= codepoint && codepoint <= 0x1FFF)
                || (0x200C <= codepoint && codepoint <= 0x200D)
                || (0x2070 <= codepoint && codepoint <= 0x218F)
                || (0x2C00 <= codepoint && codepoint <= 0x2FEF)
                || (0x3001 <= codepoint && codepoint <= 0xD7FF)
                || (0xF900 <= codepoint && codepoint <= 0xFDCF)
                || (0xFDF0 <= codepoint && codepoint <= 0xFFFD)
                || (0x10000 <= codepoint && codepoint <= 0xEFFFF)
    }

    /// Determines if the codepoint is a NameChar
    /// as defined by https://www.w3.org/TR/xml/#NT-NameChar
    fn is_name_char(&self, codepoint: u32) -> bool {

        //TODO(AR) could/should this be optimised with SIMD?

        ('a' as u32 <= codepoint && codepoint <= 'z' as u32)
            || ('A' as u32 <= codepoint && codepoint <= 'Z' as u32)
            || ('0' as u32 <= codepoint && codepoint <= '9' as u32)
            || '_' as u32 == codepoint
            || '-' as u32 == codepoint
            || '.' as u32 == codepoint
            || (0xC0 <= codepoint && codepoint <= 0xD6)     // TODO(AR) maybe combine with two lines below: (0xC0 <= codepoint && codepoint <= 0x2FF && codepoint != 0xD7 && codepoint != 0xF7)
            || (0xD8 <= codepoint && codepoint <= 0xF6)
            || (0xF8 <= codepoint && codepoint <= 0x2FF)
            || codepoint == ':' as u32
            || codepoint == 0xB7
            || (0x300 <= codepoint && codepoint <= 0x37D)   // TODO(AR) maybe combine with line below: (0x370 <= codepoint && codepoint <= 0x1FFF && codepoint != 0x37E)
            || (0x37F <= codepoint && codepoint <= 0x1FFF)
            || (0x200C <= codepoint && codepoint <= 0x200D)
            || (0x203F <= codepoint && codepoint <= 0x2040)
            || (0x2070 <= codepoint && codepoint <= 0x218F)
            || (0x2C00 <= codepoint && codepoint <= 0x2FEF)
            || (0x3001 <= codepoint && codepoint <= 0xD7FF)
            || (0xF900 <= codepoint && codepoint <= 0xFDCF)
            || (0xFDF0 <= codepoint && codepoint <= 0xFFFD)
            || (0x10000 <= codepoint && codepoint <= 0xEFFFF)
    }

    /// Determines if the codepoint is a character
    /// as defined by https://www.w3.org/TR/xml/#NT-Char
    fn is_char(&self, codepoint: u32) -> bool {

        //TODO(AR) could/should this be optimised with SIMD?

        (0x20 <= codepoint && codepoint <= 0xD7FF)                      //TODO(AR) replace vals with constants, e.g. SPACE.codepoint
                || codepoint == 0x9                                     //TODO(AR) replace vals with constants, e.g. TAB.codepoint
                || codepoint == 0xA                                     //TODO(AR) replace vals with constants, e.g. LF.codepoint
                || codepoint == 0xD                                     //TODO(AR) replace vals with constants, e.g. CR.codepoint
                || (0xE000 <= codepoint && codepoint <= 0xFFFD)
                || (0x10000 <= codepoint && codepoint <= 0x10FFFF)
    }

    /// WFC: Legal Character
    /// Implented as per https://www.w3.org/TR/xml/#wf-Legalchar
    fn wfc_legal_character(&self, codepoint: u32) -> bool {
        self.is_char(codepoint)
    }

    /// Determines if the character is a white space character
    /// as defined by https://www.w3.org/TR/xml/#NT-S
    fn is_whitespace(&self, codepoint: u32) -> bool {
        
        //TODO(AR) could/should this be optimised with SIMD?

        codepoint == 0x20
                || codepoint == 0x09
                || codepoint == 0x0D
                || codepoint == 0x0A    // TODO(AR) make these constants like: SPACE TAB CR LF
    }
}
