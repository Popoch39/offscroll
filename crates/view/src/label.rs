//! Short text built without allocating, for numbers that change every frame.

use std::fmt;

#[derive(Clone, Copy, Debug)]
pub struct Label {
    bytes: [u8; 48],
    len: usize,
}

impl Label {
    pub fn new(text: fmt::Arguments) -> Label {
        let mut label = Label { bytes: [0; 48], len: 0 };
        // Writing past the end keeps what fits: the only error `write_str` returns.
        let _ = fmt::write(&mut label, text);
        label
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}

impl fmt::Write for Label {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let end = self.len + c.len_utf8();
            if end > self.bytes.len() {
                return Err(fmt::Error);
            }
            c.encode_utf8(&mut self.bytes[self.len..end]);
            self.len = end;
        }
        Ok(())
    }
}

/// `label!("{}:{:02}", 3, 7)`
macro_rules! label {
    ($($arg:tt)*) => { $crate::label::Label::new(format_args!($($arg)*)) };
}
pub(crate) use label;

#[cfg(test)]
mod tests {
    #[test]
    fn formats_and_cuts_what_does_not_fit() {
        assert_eq!(label!("{}:{:02}", 3, 7).as_str(), "3:07");
        assert_eq!(label!("{}", "e\u{301}".repeat(30)).as_str().len(), 48);
    }
}
