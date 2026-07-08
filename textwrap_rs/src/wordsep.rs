//! Hand-rolled replacement for the `WORDSEP_RE` fancy-regex pattern.
//!
//! `fancy_regex`'s backtracking engine (needed for the lookaround in
//! `WORDSEP_RE`) is dramatically slower than a direct scan on large inputs.
//! This module reproduces the exact same tokenization as a single
//! left-to-right pass with no regex engine at all. See `constants.rs` for
//! the regex this is meant to match byte-for-byte.

#[inline]
fn is_whitespace(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ')
}

#[inline]
fn is_word_char(c: char) -> bool {
    // Approximates Python's Unicode `\w`: alphanumeric, plus underscore.
    c.is_alphanumeric() || c == '_'
}

#[inline]
fn is_digit(c: char) -> bool {
    // Approximates Python's Unicode `\d` (category Nd). `is_numeric` is
    // slightly broader (also Nl/No), but the two agree for all ASCII and
    // common-script digits, which is all that matters for hyphenation.
    c.is_numeric()
}

#[inline]
fn is_letter(c: char) -> bool {
    // `[^\d\W]`: a word char that isn't a digit.
    is_word_char(c) && !is_digit(c)
}

#[inline]
fn is_word_punct(c: char) -> bool {
    // `[\w!"'&.,?]`
    is_word_char(c) || matches!(c, '!' | '"' | '\'' | '&' | '.' | ',' | '?')
}

/// Split `text` the same way `WORDSEP_RE.find_iter` does: into maximal
/// whitespace runs, em-dash runs, and (possibly internally hyphen-split)
/// words. Empty chunks are never produced.
pub fn split_wordsep(text: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let n = chars.len();

    let byte_at = |k: usize| -> usize {
        if k < n { chars[k].0 } else { text.len() }
    };
    let ch = |k: usize| -> char { chars[k].1 };

    // `(?= lt -? lt)` starting at `pos`.
    let lookahead_letter_opt_hyphen_letter = |pos: usize| -> bool {
        if pos >= n || !is_letter(ch(pos)) {
            return false;
        }
        let p = pos + 1;
        if p < n && ch(p) == '-' {
            let p2 = p + 1;
            p2 < n && is_letter(ch(p2))
        } else {
            p < n && is_letter(ch(p))
        }
    };

    let mut result: Vec<&str> = Vec::new();
    let mut i = 0usize;

    while i < n {
        // Rule 1: any whitespace.
        if is_whitespace(ch(i)) {
            let start = i;
            while i < n && is_whitespace(ch(i)) {
                i += 1;
            }
            result.push(&text[byte_at(start)..byte_at(i)]);
            continue;
        }

        // Rule 2: em-dash between words -- (?<=word_punct) -{2,} (?=\w)
        if ch(i) == '-' && i > 0 && is_word_punct(ch(i - 1)) {
            let mut j = i;
            while j < n && ch(j) == '-' {
                j += 1;
            }
            if j - i >= 2 && j < n && is_word_char(ch(j)) {
                result.push(&text[byte_at(i)..byte_at(j)]);
                i = j;
                continue;
            }
        }

        // Rule 3: word, possibly hyphenated. `nws+?` is lazy: try to stop
        // at every position, in the same alternation order as the regex.
        let start = i;
        i += 1;
        loop {
            // (a) hyphenated word break.
            if i < n && ch(i) == '-' {
                let h = i;
                let cond1 = h >= 2 && is_letter(ch(h - 2)) && is_letter(ch(h - 1));
                let cond2 = h >= 3
                    && is_letter(ch(h - 3))
                    && ch(h - 2) == '-'
                    && is_letter(ch(h - 1));
                if (cond1 || cond2) && lookahead_letter_opt_hyphen_letter(h + 1) {
                    i = h + 1;
                    break;
                }
            }

            // (b) end of word: whitespace or end of string.
            if i >= n || is_whitespace(ch(i)) {
                break;
            }

            // (c) em-dash: (?<=word_punct) (?=-{2,}\w)
            if is_word_punct(ch(i - 1)) {
                let mut j = i;
                while j < n && ch(j) == '-' {
                    j += 1;
                }
                if j - i >= 2 && j < n && is_word_char(ch(j)) {
                    break;
                }
            }

            i += 1;
        }
        result.push(&text[byte_at(start)..byte_at(i)]);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::WORDSEP_RE;

    fn reference_split(input: &str) -> Vec<&str> {
        WORDSEP_RE
            .find_iter(input)
            .map(|v| v.unwrap().as_str())
            .filter(|v| !v.is_empty())
            .collect()
    }

    fn check(input: &str) {
        assert_eq!(
            split_wordsep(input),
            reference_split(input),
            "mismatch for input {:?}",
            input
        );
    }

    #[test]
    fn matches_reference_on_basic_cases() {
        check("foo bar");
        check("foo--bar");
        check("");
        check("   ");
        check("foo");
        check("foo   bar   baz");
        check("self-driving car");
        check("a-b-c");
        check("a-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        check("x--y");
        check("foo --bar");
        check("It's just--well, ok");
        check("multi-word-hyphenated-example here");
        check("under_score-word here");
        check("a-b-c-d-e word");
        check("trailing-");
        check("-leading");
        check("--");
        check("---");
        check("a---b");
        check("\t\n\x0b\x0c\r foo\t\nbar");
        check("word1-word2 and word3--word4");
        check("caf\u{e9}-au-lait word");
    }

    #[test]
    fn no_empty_chunks() {
        for input in ["", " ", "  a  ", "a", "-", "--", "a-"] {
            assert!(split_wordsep(input).iter().all(|c| !c.is_empty()));
        }
    }
}
