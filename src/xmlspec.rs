/// Acts as in interface to abstract the difference
/// between XML 1.0 and XML 1.1
pub trait XmlSpecification {

    /// Determines if the codepoint is a NameStartChar
    fn is_name_start_char(&self, codepoint: u32) -> bool;

    /// Determines if the codepoint is a NameChar
    fn is_name_char(&self, codepoint: u32) -> bool;

    /// Determines if the codepoint is a character
    fn is_char(&self, codepoint: u32) -> bool;

    /// WFC: Legal Character
    fn wfc_legal_character(&self, codepoint: u32) -> bool;
    
    /// Determines if the character is a white space character
    fn is_whitespace(&self, codepoint: u32) -> bool;
}