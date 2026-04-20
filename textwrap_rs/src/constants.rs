use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

// https://github.com/python/cpython/blob/606e496dd6e2ace298532da200169124c26ae0f2/Lib/textwrap.py#L69
static UNICODE_WHITESPACE_TRANS: LazyLock<HashMap<u8, i32>> = LazyLock::new(|| {
    let mut map: HashMap<u8, i32> = HashMap::new();
    map.insert(b'\t', 32);
    map.insert(b'\n', 32);
    map.insert(b'\r', 32);

    map.insert(b'\x0b', 32);
    map.insert(b'\x0c', 32);
    map
    // для пробела не делал замены ибо зачем?
});

pub static WORDSEP_SIMPLE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\t\n\x0b\x0c\r ]+|[^\t\n\x0b\x0c\r ]+").expect("Invalid regex pattern")
});
