use regex::Regex;

use std::sync::LazyLock;

pub static WORDSEP_SIMPLE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\t\n\x0b\x0c\r ]+|[^\t\n\x0b\x0c\r ]+").expect("Invalid regex pattern")
});

// TODO: стандартный модуль RE для RUST не поддерживает look-ahead и прочее
// нужно искать сторонний модуль.
// pub static WORDSEP_RE: LazyLock<Regex> = LazyLock::new(|| {
//
//     let _whitespace = "\t\n\x0b\x0c\r ";
//     let word_punct = "[\"\\w!\"'&.,?]";
//     let letter = r"[^\d\W]";
//     let whitespace = format!(r"[{}]", regex::escape(_whitespace));
//     let nowhitespace = format!(r"[^{}]", &whitespace[2..]); // убираем "[^" в начале и "]" в конце
//
//     // Экранируем обратные слеши для строки Rust
//     let whitespace_escaped = whitespace.as_str();
//     let nowhitespace_escaped = nowhitespace.as_str();
//
//     let pattern = format!(
// r"(?# any whitespace)
// {ws}+
// | (?# em-dash between words)
// (?<={wp}) -{{2,}} (?=\w)
// | (?# word, possibly hyphenated)
// {nws}+? (?:
// (?# hyphenated word)
// -(?: (?<={lt}{{2}}-) | (?<={lt}-{lt}-))
// (?= {lt} -? {lt})
// | (?# end of word)
// (?={ws}|\Z)
// | (?# em-dash)
// (?<={wp}) (?=-{{2,}}\w)
// ))",
//     wp = word_punct,
//     lt = letter,
//     ws = whitespace_escaped,
//     nws = nowhitespace_escaped
// );
//
//     Regex::new(&pattern).expect("Invalid regex pattern")
// });
