use std::time::Instant;
use textwrap_rs::str::{expand_tabs, translate};
use textwrap_rs::utils::wrap_chunks;
use textwrap_rs::constants::{WORDSEP_RE, WORDSEP_SIMPLE_RE};

fn main() {
    let text = std::fs::read_to_string("text.txt").unwrap();

    let t0 = Instant::now();
    let expanded = expand_tabs(&text, 8);
    println!("expand_tabs: {:?}", t0.elapsed());

    let t0 = Instant::now();
    let translated = translate(expanded.as_slice());
    println!("translate: {:?}", t0.elapsed());

    let text2 = String::from_utf8(translated).unwrap();

    let t0 = Instant::now();
    let chunks: Vec<&str> = WORDSEP_RE
        .find_iter(&text2)
        .map(|v| v.unwrap().as_str())
        .filter(|v| !v.is_empty())
        .collect();
    println!("WORDSEP_RE (fancy_regex) split: {:?}, chunks: {}", t0.elapsed(), chunks.len());

    let t0 = Instant::now();
    let chunks_simple: Vec<&str> = WORDSEP_SIMPLE_RE
        .find_iter(&text2)
        .map(|m| m.as_str())
        .filter(|v| !v.is_empty())
        .collect();
    println!("WORDSEP_SIMPLE_RE (regex) split: {:?}, chunks: {}", t0.elapsed(), chunks_simple.len());

    let t0 = Instant::now();
    let r = wrap_chunks(chunks.clone(), 30, "", "", true, true, true, None, " [...]").unwrap();
    println!("wrap_chunks (break_on_hyphens): {:?}, lines: {}", t0.elapsed(), r.len());

    let t0 = Instant::now();
    let r2 = wrap_chunks(chunks_simple.clone(), 30, "", "", true, true, false, None, " [...]").unwrap();
    println!("wrap_chunks (simple): {:?}, lines: {}", t0.elapsed(), r2.len());
}
