use std::time::Instant;
use textwrap_rs::str::{expand_tabs, translate};
use textwrap_rs::utils::wrap_chunks;
use textwrap_rs::constants::{WORDSEP_RE, WORDSEP_SIMPLE_RE};
use textwrap_rs::wordsep::split_wordsep;

fn prepare(path: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let expanded = expand_tabs(&text, 8);
    let translated = translate(expanded.as_slice());
    String::from_utf8(translated).unwrap()
}

fn check_diff(name: &str, text: &str) {
    let reference: Vec<&str> = WORDSEP_RE
        .find_iter(text)
        .map(|v| v.unwrap().as_str())
        .filter(|v| !v.is_empty())
        .collect();
    let scanned = split_wordsep(text);
    if reference == scanned {
        println!("{name}: MATCH ({} chunks)", reference.len());
    } else {
        println!("{name}: MISMATCH! reference={} scanned={}", reference.len(), scanned.len());
        for (i, (a, b)) in reference.iter().zip(scanned.iter()).enumerate() {
            if a != b {
                println!("  first diff at chunk {i}: reference={a:?} scanned={b:?}");
                break;
            }
        }
    }
}

fn main() {
    let text2 = prepare("text.txt");

    check_diff("text.txt", &text2);
    if let Ok(cargo_lock) = std::fs::read_to_string("../Cargo.lock") {
        check_diff("Cargo.lock", &cargo_lock);
    }

    let t0 = Instant::now();
    let chunks: Vec<&str> = WORDSEP_RE
        .find_iter(&text2)
        .map(|v| v.unwrap().as_str())
        .filter(|v| !v.is_empty())
        .collect();
    println!("WORDSEP_RE (fancy_regex) split: {:?}, chunks: {}", t0.elapsed(), chunks.len());

    let t0 = Instant::now();
    let chunks_scanned: Vec<&str> = split_wordsep(&text2);
    println!("split_wordsep (hand-rolled scanner) split: {:?}, chunks: {}", t0.elapsed(), chunks_scanned.len());

    let t0 = Instant::now();
    let chunks_simple: Vec<&str> = WORDSEP_SIMPLE_RE
        .find_iter(&text2)
        .map(|m| m.as_str())
        .filter(|v| !v.is_empty())
        .collect();
    println!("WORDSEP_SIMPLE_RE (regex) split: {:?}, chunks: {}", t0.elapsed(), chunks_simple.len());

    let t0 = Instant::now();
    let r = wrap_chunks(chunks_scanned.clone(), 30, "", "", true, true, true, None, " [...]").unwrap();
    println!("wrap_chunks (break_on_hyphens): {:?}, lines: {}", t0.elapsed(), r.len());

    let t0 = Instant::now();
    let r2 = wrap_chunks(chunks_simple.clone(), 30, "", "", true, true, false, None, " [...]").unwrap();
    println!("wrap_chunks (simple): {:?}, lines: {}", t0.elapsed(), r2.len());
}
