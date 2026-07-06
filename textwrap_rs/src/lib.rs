#![doc = include_str!("../inner_doc/crate.md")]
use crate::constants::{WORDSEP_SIMPLE_RE, WORDSEP_RE};
use crate::splitlines::SplitLines;
use crate::str::translate;

pub mod constants;
pub mod errors;
pub mod splitlines;
pub mod str;
pub mod utils;
pub mod config;

use itertools::Itertools;
use crate::config::Config;

/// Remove any common leading whitespace from every line in text.
///
///
/// # Examples
/// Removes the first 4 spaces from each line
/// ```rust
///
/// let input = "    Hello\n      world\n";
/// let output = textwrap_rs::dedent(input);
/// assert_eq!(output, "Hello\n  world\n");
/// ```
pub fn dedent(text: &str) -> String {

    fn extract_indent(line: &str) -> &str {
        let mut finish: usize = 0;
        for byte in line.bytes() {
            match byte {
                b' ' | b'\t' => finish += 1,
                _ => break,
            }
        }
        &line[0..finish]
    }

    let mut iter = text.splitlines();

    let mut indent: Option<&str> = None;

    while let Some(line) = iter.next() {
        if !line.trim().is_empty() {
            indent = Some(extract_indent(line));
            break;
        }
    }

    if indent.is_none() {
        return String::from(text);
    }
    let mut indent = indent.unwrap();

    if indent.len() == 0 {
        return String::from(text);
    }

    for new_line in iter {
        let mut index = 0;
        for (indent_byte, byte) in indent.bytes().zip(new_line.bytes()) {
            if indent_byte != byte {
                break;
            }
            index += 1;
        }
        indent = &indent[0..index];
    }

    let mut result = String::with_capacity(text.len());
    for line in text.lines() {
        if line.trim().is_empty() {
            result.push_str(line.trim());
        } else {
            result.push_str(&line[indent.len()..]);
        }
        result.push('\n');
    }
    result
}

/// Wraps the single paragraph in text (a string) so every line is at most width characters long.
/// Returns a list of output lines, without final newlines.
pub fn wrap(
    text: &str,
    config: &Config,
) -> errors::Result<Vec<String>> {
    let mut result = text.as_bytes().to_vec();
    if config.expand_tabs {
        result = crate::str::expand_tabs(text, config.tabsize);
    }
    if config.replace_whitespace {
        result = translate(result.as_slice());
    }

    let text = String::from_utf8(result).unwrap();

    let chunks: Vec<&str> = if config.break_on_hyphens {
        WORDSEP_RE.find_iter(&text)
            .map(|v| {v.unwrap().as_str()})
            .filter(|v| v.is_empty() == false)
            .collect()
    } else {
        WORDSEP_SIMPLE_RE
            .find_iter(&text)
            .map(|m| m.as_str())
            .filter(|v| v.is_empty() == false)
            .collect()
    };

    utils::wrap_chunks(
        chunks,
        config.width,
        config.initial_indent.as_str(),
        config.subsequent_indent.as_str(),
        config.drop_whitespace,
        config.break_long_words,
        config.break_on_hyphens,
        config.max_lines,
        config.placeholder.as_str(),
    )
}

/// Collapse and truncate the given text to fit in the given width.
pub fn shorten(
    text: &str,
    config: &Config,
) -> errors::Result<String> {

    let config = config.clone().max_lines(1);
    let text = text.trim().split_whitespace().join(" ");
    wrap(&text, &config).and_then(|r| Ok(r.join("\n")))
}

/// Reformat the single paragraph in 'text' to fit in lines of no
/// more than `width` columns, and return a new string
/// containing the entire wrapped paragraph.
pub fn fill(text: &str, config: &Config) -> errors::Result<String> {
    wrap(text, config).and_then(|result| Ok(result.join("\n")))
}

/// Add prefix to the beginning of selected lines in text.
///
/// Prefix is added to all lines that do not consist
/// solely of whitespace (including any line endings).
///
/// # Examples
/// ```rust
/// assert_eq!(
///     textwrap_rs::indent("Hello,\n\n world", "  "),
///     "  Hello,\n\n   world"
/// )
/// ```
pub fn indent(text: &str, prefix: &str) -> String {
    let lines = text.splitlines().collect::<Vec<&str>>();
    let mut result = String::with_capacity(text.len() + lines.len() * prefix.len());
    for line in text.splitlines() {
        if line.trim().is_empty() {
            result.push_str(line)
        } else {
            result.push_str(prefix);
            result.push_str(line);
        }
    }
    result
}