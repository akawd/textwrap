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
        // TODO
        // if chunks.is_empty() == false && len(chunks[-1]) > width:
        //     self._handle_long_word(chunks, cur_line, cur_len, width)
        // cur_len = sum(map(len, cur_line))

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

// TODO: не тестировал, не встраивал никуда
fn handle_long_word(
    chunks: &mut Vec<&str>,
    cur_line: & mut Vec<String>,
    cur_len: usize,
    width: usize,
    break_long_words: bool,
    break_on_hyphens: bool,
) {
    if chunks.is_empty() {
        return;
    }

    if !break_on_hyphens {
        let latest = chunks.pop().unwrap();
        cur_line.push(latest.to_string());
        return
    }

    let space_left = if width < 1 { 1 } else { width - cur_len };

    let mut end = space_left;
    if cur_line
        .last()
        .is_some_and(|latest_chunk| latest_chunk.chars().count() > space_left)
    {
        let latest_chunk = cur_line.last().unwrap();
        if let Some(hyphen) = latest_chunk[..space_left].rfind('-') {
            if hyphen > 0 && latest_chunk[..hyphen].chars().any(|c| c != '-') {
                end = hyphen + 1;
            }
        }
    }

    let latest = chunks.pop().unwrap();
    cur_line.push(latest[..end].to_string());
    chunks.push(&latest[end..]);

}
