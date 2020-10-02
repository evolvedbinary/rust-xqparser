/// An extent within a String
/// the `from` is inclusive whilst the `to` is exclusive
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Extent(pub usize, pub usize);

impl Extent {

    /// Get the from index of the extent (inclusive)
    pub fn from(&self) -> usize {
        self.0
    }
    
    /// Get the end index of the extent (exclusive)
    pub fn to(&self) -> usize {
        self.1
    }
}

/// A character position within the input
/// A tuple of (line, column)
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Location(pub u32, pub u32);

impl Location {
    pub fn new(line: u32, column: u32) -> Location {
        Location(line, column)
    }

    pub fn line(&self) -> u32 {
        self.0
    }

    pub fn column(&self) -> u32 {
        self.1
    }

    /// moves the current location to the next line(s)
    pub fn advance(&mut self, lines: u32, column: u32) {
        self.0 += lines;
        self.1 = column;
    }

    pub fn advance_column(&mut self, columns: u32) {
        self.1 += columns;
    }
}