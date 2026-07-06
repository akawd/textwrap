use std::sync::LazyLock;

use regex::Regex;

use fancy_regex::Regex as FancyRegex;

pub static WORDSEP_SIMPLE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\t\n\x0b\x0c\r ]+|[^\t\n\x0b\x0c\r ]+").expect("Invalid regex pattern")
});

pub static WORDSEP_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    let letter = r"[^\d\W]";
    let whitespace = "[\t\n\x0b\x0c\r\\ ]";
    let nonwhitespace = "[^\t\n\x0b\x0c\r\\ ]";
    let word_punct = r#"[\w!"\'&.,?]"#;

    FancyRegex::new(&format!(
        concat!(
            // any whitespace
            "{whitespace}+",
            // em-dash between words
            r"|(?<={word_punct})-{{2,}}(?=\w)",
            // word, possibly hyphenated
            "|{nonwhitespace}+?(?:",
                // hyphenated word
                "-(?:(?<={letter}{{2}}-)|(?<={letter}-{letter}-))",
                "(?={letter}-?{letter})",
                // end of word
                r"|(?={whitespace}|\z)",
                // em-dash
                r"|(?<={word_punct})(?=-{{2,}}\w))"
        ), letter=letter, whitespace=whitespace, nonwhitespace=nonwhitespace, word_punct=word_punct
    )).expect("Invalid regex pattern")
});

#[cfg(test)]
mod test {
    use super::*;

    fn split(input: &str) -> Vec<&str> {
        WORDSEP_RE.find_iter(input).map(
            |v| {v.unwrap().as_str()}
        ).filter(|v| v.trim().is_empty() == false).collect::<Vec<&str>>()
    }

    #[test]
    fn check_wordsep_re() {
        let input = "foo bar";
        assert_eq!(split(input), ["foo", "bar"]);

        let input = "foo--bar";
        assert_eq!(split(input), ["foo", "--", "bar"]);
    }
}