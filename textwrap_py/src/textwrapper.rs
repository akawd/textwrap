use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use textwrap_rs::str::{expand_tabs, translate};
use textwrap_rs::utils::wrap_chunks;
use textwrap_rs::constants::{WORDSEP_RE, WORDSEP_SIMPLE_RE};

static DEFAULT_WIDTH: usize = 70;
static DEFAULT_TABSIZE: u8 = 8;
static DEFAULT_PLACEHOLDER: &str = " [...]";

#[pyclass]
pub struct TextWrapper {
    #[pyo3(get, set)]
    width: usize,
    #[pyo3(get, set)]
    initial_indent: Option<String>,
    #[pyo3(get, set)]
    subsequent_indent: Option<String>,
    #[pyo3(get, set)]
    expand_tabs: bool,
    #[pyo3(get, set)]
    replace_whitespace: bool,
    // Accepted for API compatibility but currently unused: textwrap_rs
    // doesn't implement sentence-ending detection yet.
    #[pyo3(get, set)]
    fix_sentence_endings: bool,
    #[pyo3(get, set)]
    break_long_words: bool,
    #[pyo3(get, set)]
    drop_whitespace: bool,
    #[pyo3(get, set)]
    break_on_hyphens: bool,
    #[pyo3(get, set)]
    tabsize: u8,
    #[pyo3(get, set)]
    max_lines: Option<usize>,
    #[pyo3(get, set)]
    placeholder: String,
}

#[pymethods]
impl TextWrapper {
    #[new]
    #[pyo3(signature = (
		width=None, initial_indent=None, subsequent_indent=None,
		expand_tabs=None, replace_whitespace=None, fix_sentence_endings=None,
		break_long_words=None, drop_whitespace=None, break_on_hyphens=None,
		tabsize=None, max_lines=None, placeholder=None
	))]
    fn __new__(
        width: Option<usize>,
        initial_indent: Option<String>,
        subsequent_indent: Option<String>,
        expand_tabs: Option<bool>,
        replace_whitespace: Option<bool>,
        fix_sentence_endings: Option<bool>,
        break_long_words: Option<bool>,
        drop_whitespace: Option<bool>,
        break_on_hyphens: Option<bool>,
        tabsize: Option<u8>,
        max_lines: Option<usize>,
        placeholder: Option<String>,
    ) -> Self {
        let width = width.unwrap_or(DEFAULT_WIDTH);
        let expand_tabs = expand_tabs.unwrap_or(true);
        let replace_whitespace = replace_whitespace.unwrap_or(true);
        let fix_sentence_endings = fix_sentence_endings.unwrap_or(false);
        let break_long_words = break_long_words.unwrap_or(true);
        let drop_whitespace = drop_whitespace.unwrap_or(true);
        let break_on_hyphens = break_on_hyphens.unwrap_or(true);
        let tabsize = tabsize.unwrap_or(DEFAULT_TABSIZE);
        let placeholder = placeholder.unwrap_or(DEFAULT_PLACEHOLDER.to_string());

        TextWrapper {
            width,
            initial_indent,
            subsequent_indent,
            expand_tabs,
            replace_whitespace,
            fix_sentence_endings,
            break_long_words,
            drop_whitespace,
            break_on_hyphens,
            tabsize,
            max_lines,
            placeholder,
        }
    }

    /// wrap(text : string) -> [string]
    ///
    /// Reformat the single paragraph in 'text' so it fits in lines of
    /// no more than 'self.width' columns, and return a list of wrapped
    /// lines.  Tabs in 'text' are expanded with string.expandtabs(),
    /// and all other whitespace characters (including newline) are
    /// converted to space.
    ///
    /// https://github.com/python/cpython/blob/606e496dd6e2ace298532da200169124c26ae0f2/Lib/textwrap.py#L350
    fn wrap(slf: &Bound<'_, Self>, text: &str) -> PyResult<Vec<String>> {
		use std::time::Instant;
		let t = Instant::now();
        let wrapper = slf.borrow();
        let mut result = text.as_bytes().to_vec();
		 
        if wrapper.expand_tabs {
            result = expand_tabs(text, wrapper.tabsize);
        }
        if wrapper.replace_whitespace {
            result = translate(result.as_slice());
        }

        let text = String::from_utf8(result)?;

        let chunks: Vec<&str> = if wrapper.break_on_hyphens {
            WORDSEP_RE
                .find_iter(&text)
                .map(|v| v.unwrap().as_str())
                .filter(|v| !v.is_empty())
                .collect()
        } else {
            WORDSEP_SIMPLE_RE
                .find_iter(&text)
                .map(|m| m.as_str())
                .filter(|v| !v.is_empty())
                .collect()
        };

        let r = wrap_chunks(
            chunks,
            wrapper.width,
            wrapper.initial_indent.as_deref().unwrap_or(""),
            wrapper.subsequent_indent.as_deref().unwrap_or(""),
            wrapper.drop_whitespace,
            wrapper.break_long_words,
            wrapper.break_on_hyphens,
            wrapper.max_lines,
            wrapper.placeholder.as_str(),
        )
        .map_err(|e| PyValueError::new_err(e.to_string()));
		
		println!("Elapsed time: {:?}", t.elapsed());
		r
    }

    /// fill(text : string) -> string
    ///
    /// Reformat the single paragraph in 'text' to fit in lines of no
    /// more than 'self.width' columns, and return a new string
    /// containing the entire wrapped paragraph.
    fn fill(slf: &Bound<'_, Self>, text: &str) -> PyResult<String> {
        Ok(Self::wrap(slf, text)?.join("\n"))
    }
}
