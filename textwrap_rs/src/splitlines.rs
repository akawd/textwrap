#[allow(unused)]
pub struct SplitLineIter<'a> {
    text: &'a str,
    i: usize,
    start: usize,
    exhausted: bool,
}

impl<'a> Iterator for SplitLineIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.exhausted {
            return None;
        }

        let bytes = self.text.as_bytes();

        while self.i < bytes.len() {
            let step = match bytes[self.i] {
                b'\n' | b'\x0b' | b'\x0c' | b'\x1c' | b'\x1d' | b'\x1e' => 1,
                b'\r' => {
                    if bytes.get(self.i + 1) == Some(&b'\n') {
                        2
                    } else {
                        1
                    }
                }
                // \x85 = U+0085 Next Line (UTF-8: C2 85)
                0xC2 if bytes.get(self.i + 1) == Some(&0x85) => 2,
                // U+2028 Line Separator (E2 80 A8), U+2029 Paragraph Separator (E2 80 A9)
                0xE2 if bytes.get(self.i + 1) == Some(&0x80)
                    && matches!(bytes.get(self.i + 2), Some(&0xA8) | Some(&0xA9)) =>
                {
                    3
                }
                _ => {
                    self.i += 1;
                    continue;
                }
            };

            self.i += step;
            let start = self.start;
            self.start = self.i;
            return Some(&self.text[start..self.i]);
        }

        self.exhausted = true;
        if self.start < self.text.len() {
            return Some(&self.text[self.start..]);
        };

        None
    }
}

#[allow(unused)]
pub trait SplitLines {
    /// Разбиение строк в соответствии с:
    /// https://docs.python.org/3/library/stdtypes.html#str.splitlines
    ///
    /// ```text
    /// \n      Line Feed
    /// \r      Carriage Return
    /// \r\n    Carriage Return + Line Feed
    /// \x0b    Line Tabulation
    /// \x0c    Form Feed
    /// \x1c    File Separator
    /// \x1d    Group Separator
    /// \x1e    Record Separator
    /// \x85    Next Line (C1 Control Code)
    /// \u2028  Line Separator
    /// \u2029  Paragraph Separator
    /// ```
    fn splitlines(&self) -> SplitLineIter<'_>;
}

impl SplitLines for str {
    fn splitlines(&self) -> SplitLineIter<'_> {
        SplitLineIter {
            text: &self,
            i: 0,
            start: 0,
            exhausted: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_splitlines() {
        assert_eq!(Vec::from_iter("foo".splitlines()), vec!["foo"]);
        assert_eq!("foo\n".splitlines().collect::<Vec<&str>>(), vec!["foo\n"]);
        assert_eq!(
            "foo\nbar\n".splitlines().collect::<Vec<&str>>(),
            vec!["foo\n", "bar\n"]
        );
        assert_eq!(
            "foo\nbar\naaa".splitlines().collect::<Vec<&str>>(),
            vec!["foo\n", "bar\n", "aaa"]
        );
        assert_eq!(
            "foo\nbar\r\naaa".splitlines().collect::<Vec<&str>>(),
            vec!["foo\n", "bar\r\n", "aaa"]
        );
    }
}
