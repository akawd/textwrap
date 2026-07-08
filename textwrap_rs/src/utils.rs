use crate::errors;
use crate::errors::Result;

pub fn wrap_chunks(
    chunks: Vec<&str>,
    width: usize,
    initial_indent: &str,
    subsequent_indent: &str,
    drop_whitespace: bool,
    break_long_words: bool,
    break_on_hyphens: bool,
    max_lines: Option<usize>,
    placeholder: &str,
) -> Result<Vec<String>> {
    let mut lines: Vec<String> = vec![];

    if let Some(max_lines) = max_lines {
        let indent = if max_lines > 1 {
            subsequent_indent
        } else {
            initial_indent
        };
        if indent.len() + placeholder.trim().len() > width {
            return Err(errors::TextwrapRSError::PlaceholderTooLarge);
        }
    }

    let mut chunks = chunks;
    chunks.reverse();

    'main_loop: while chunks.len() > 0 {
        // Start the list of chunks that will make up the current line.
        // cur_len is just the length of all the chunks in cur_line.
        let mut cur_line: Vec<&str> = vec![];
        let mut cur_len: usize = 0;

        // Figure out which static string will prefix this line.
        let indent = if lines.is_empty() {
            initial_indent
        } else {
            subsequent_indent
        };

        let width = width - indent.len();

        // First chunk in line is whitespace -- drop it, unless this
        // is the very beginning of the text (i.e. no lines started yet).
        if drop_whitespace
            && lines.is_empty() == false
            && chunks.last().is_some_and(|s| s.trim().is_empty())
        {
            chunks.pop();
        }

        while chunks
            .last()
            .is_some_and(|latest_chunk| cur_len as usize + latest_chunk.len() <= width)
        {
            // Can at least squeeze this chunk onto the current line.
            let latest = chunks.pop().unwrap();
            cur_line.push(latest);
            cur_len = cur_len.saturating_add(latest.len());
        }

        // The current line is full, and the next chunk is too big to
        // fit on *any* line (not just this one).
        if chunks.is_empty() == false && chunks.last().unwrap().len() > width {
            handle_long_word(
                &mut chunks,
                &mut cur_line,
                cur_len,
                width,
                break_long_words,
                break_on_hyphens,
            );
            cur_len = cur_line.iter().map(|c| c.len()).sum();
        }

        // If the last chunk on this line is all whitespace, drop it.
        if drop_whitespace
            && cur_line.is_empty() == false
            && cur_line.last().is_some_and(|s| s.trim().is_empty())
        {
            let deleted = cur_line.pop().unwrap();
            cur_len = cur_len.saturating_sub(deleted.len());
        }


        if cur_line.is_empty() == false {
            if max_lines.is_none_or(|max_lines| lines.len() + 1 < max_lines)
                || (
                    chunks.is_empty()
                    || drop_whitespace
                    && chunks.len() == 1
                    && chunks.first().is_some_and(|s| s.trim().is_empty())
                )
                && cur_len <= width
            {
                // Convert current line back to a string and store it in
                // list of all lines (return value).
                let mut line = String::with_capacity(indent.len() + cur_len);
                line.push_str(indent);
                cur_line.iter().for_each(|c| line.push_str(c));
                lines.push(line);
                //
                // lines.push(
                //     format!("{}{}", indent, cur_line.join(""))
                // )
            } else {
                while cur_line.is_empty() == false {
                    let latest_word = cur_line.last().unwrap();
                    if latest_word.trim().is_empty() == false && cur_len as usize + placeholder.len() <= width {
                        cur_line.push(placeholder);
                        lines.push(
                            // TODO: не эффективно наверно? лишней аллокации можно избежать?
                            format!("{}{}", indent, cur_line.join(""))
                        );
                        break 'main_loop;
                    }

                    let deleted = cur_line.pop().unwrap();
                    cur_len = cur_len.saturating_sub(deleted.len());
                }

                // TODO: что за кейс?
                if lines.is_empty() == false {
                    let prev_line = lines.last().unwrap().trim().to_string();
                    if prev_line.len() + placeholder.len() <= width {
                        let prev_line_index = lines.len() - 1;
                        lines[prev_line_index] = prev_line + placeholder;
                        break;
                    }
                }
                lines.push(format!("{}{}", indent, placeholder.trim_start()));
                break;
            }
        }
    }

    Ok(lines)
}

/// Handle a chunk of text (most likely a word, not whitespace) that
/// is too long to fit in any line.
///
/// https://github.com/python/cpython/blob/606e496dd6e2ace298532da200169124c26ae0f2/Lib/textwrap.py#L279
fn handle_long_word<'a>(
    chunks: &mut Vec<&'a str>,
    cur_line: &mut Vec<&'a str>,
    cur_len: usize,
    width: usize,
    break_long_words: bool,
    break_on_hyphens: bool,
) {
    // Figure out when indent is larger than the specified width, and make
    // sure at least one character is stripped off on every pass.
    let space_left = if width < 1 { 1 } else { width - cur_len };

    // If break_on_hyphens is true, we attempt to break the long word
    // into two words that are hyphenated correctly.
    if break_long_words {
        let chunk = *chunks.last().unwrap();
        let mut end = space_left.min(chunk.len());

        if break_on_hyphens && chunk.len() > space_left {
            // break after last hyphen, but only if there are
            // non-hyphens before it
            if let Some(hyphen) = chunk[..end].rfind('-') {
                if hyphen > 0 && chunk[..hyphen].chars().any(|c| c != '-') {
                    end = hyphen + 1;
                }
            }
        }

        // Don't split in the middle of a UTF-8 character.
        while end > 0 && !chunk.is_char_boundary(end) {
            end -= 1;
        }

        let chunk = chunks.pop().unwrap();
        cur_line.push(&chunk[..end]);
        if end < chunk.len() {
            chunks.push(&chunk[end..]);
        }
    } else if cur_line.is_empty() {
        // Otherwise, we have to preserve the long word intact. Only add
        // it to the current line if there's nothing already there --
        // that minimizes how much we violate the width constraint.
        cur_line.push(chunks.pop().unwrap());
    }
    // If we're not allowed to break this long word, and there's already
    // text on the current line, do nothing. Next time through the main
    // loop of wrap_chunks(), we'll wind up here again, but cur_len will
    // be zero, so the next line will start with the long word.
}
