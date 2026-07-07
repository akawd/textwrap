mod textwrapper;

#[pyo3::pymodule]
mod textwrap2 {
    use crate::textwrapper::TextWrapper;
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyFunction;
    use textwrap_rs;
    use textwrap_rs::config::Config;
    use textwrap_rs::splitlines::SplitLines;

    #[pymodule_init]
    fn init_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_class::<TextWrapper>()?;
        Ok(())
    }

    /// Build a Config from the same keyword arguments TextWrapper accepts.
    ///
    /// `fix_sentence_endings` is accepted (to match the Python signature) but
    /// has no effect: textwrap_rs::config::Config has no such field yet.
    fn make_config(
        width: usize,
        initial_indent: Option<&str>,
        subsequent_indent: Option<&str>,
        expand_tabs: Option<bool>,
        replace_whitespace: Option<bool>,
        break_long_words: Option<bool>,
        drop_whitespace: Option<bool>,
        break_on_hyphens: Option<bool>,
        tabsize: Option<u8>,
        max_lines: Option<usize>,
        placeholder: Option<&str>,
    ) -> Config {
        let mut config = Config::default().width(width);
        if let Some(v) = initial_indent {
            config = config.initial_indent(v);
        }
        if let Some(v) = subsequent_indent {
            config = config.subsequent_indent(v);
        }
        if let Some(v) = expand_tabs {
            config = config.expand_tabs(v);
        }
        if let Some(v) = replace_whitespace {
            config = config.replace_whitespace(v);
        }
        if let Some(v) = break_long_words {
            config = config.break_long_words(v);
        }
        if let Some(v) = drop_whitespace {
            config = config.drop_whitespace(v);
        }
        if let Some(v) = break_on_hyphens {
            config = config.break_on_hyphens(v);
        }
        if let Some(v) = tabsize {
            config = config.tabsize(v);
        }
        if let Some(v) = max_lines {
            config = config.max_lines(v);
        }
        if let Some(v) = placeholder {
            config = config.placeholder(v);
        }
        config
    }

    /// Add prefix to the beginning of selected lines in text.
    #[pyfunction(signature = (text, prefix, predicate=None))]
    fn indent(text: &str, prefix: &str, predicate: Option<Py<PyFunction>>) -> PyResult<String> {
        match predicate {
            Some(predicate) => {
                let lines = text.splitlines().collect::<Vec<&str>>();
                let mut result = String::with_capacity(text.len() + lines.len() * prefix.len());
                Python::attach(|py| {
                    let func = predicate.bind(py);
                    for line in text.lines() {
                        let do_prefix: bool = func.call1((line,))?.extract()?;
                        if do_prefix {
                            result.push_str(prefix);
                            result.push_str(line);
                        } else {
                            result.push_str(line)
                        }
                    }
                    Ok(result)
                })
            }
            None => {
                Ok(textwrap_rs::indent(&text, prefix))
            }
        }
    }

    /// Remove any common leading whitespace from every line in text.
    #[pyfunction]
    fn dedent(text: &str) -> String {
        textwrap_rs::dedent(text)
    }

    /// Wrap the single paragraph in text, returning a list of wrapped lines.
    #[pyfunction(signature = (
        text, width=70, *, initial_indent=None, subsequent_indent=None,
        expand_tabs=None, replace_whitespace=None, fix_sentence_endings=None,
        break_long_words=None, drop_whitespace=None, break_on_hyphens=None,
        tabsize=None, max_lines=None, placeholder=None
    ))]
    fn wrap(
        text: &str,
        width: usize,
        initial_indent: Option<&str>,
        subsequent_indent: Option<&str>,
        expand_tabs: Option<bool>,
        replace_whitespace: Option<bool>,
        fix_sentence_endings: Option<bool>,
        break_long_words: Option<bool>,
        drop_whitespace: Option<bool>,
        break_on_hyphens: Option<bool>,
        tabsize: Option<u8>,
        max_lines: Option<usize>,
        placeholder: Option<&str>,
    ) -> PyResult<Vec<String>> {
        let _ = fix_sentence_endings;
        let config = make_config(
            width, initial_indent, subsequent_indent, expand_tabs, replace_whitespace,
            break_long_words, drop_whitespace, break_on_hyphens, tabsize, max_lines, placeholder,
        );
        textwrap_rs::wrap(text, &config).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Fill the single paragraph in text, returning a single wrapped string.
    #[pyfunction(signature = (
        text, width=70, *, initial_indent=None, subsequent_indent=None,
        expand_tabs=None, replace_whitespace=None, fix_sentence_endings=None,
        break_long_words=None, drop_whitespace=None, break_on_hyphens=None,
        tabsize=None, max_lines=None, placeholder=None
    ))]
    fn fill(
        text: &str,
        width: usize,
        initial_indent: Option<&str>,
        subsequent_indent: Option<&str>,
        expand_tabs: Option<bool>,
        replace_whitespace: Option<bool>,
        fix_sentence_endings: Option<bool>,
        break_long_words: Option<bool>,
        drop_whitespace: Option<bool>,
        break_on_hyphens: Option<bool>,
        tabsize: Option<u8>,
        max_lines: Option<usize>,
        placeholder: Option<&str>,
    ) -> PyResult<String> {
        let _ = fix_sentence_endings;
        let config = make_config(
            width, initial_indent, subsequent_indent, expand_tabs, replace_whitespace,
            break_long_words, drop_whitespace, break_on_hyphens, tabsize, max_lines, placeholder,
        );
        textwrap_rs::fill(text, &config).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Collapse and truncate the given text to fit in the given width.
    #[pyfunction(signature = (
        text, width, *, initial_indent=None, subsequent_indent=None,
        expand_tabs=None, replace_whitespace=None, fix_sentence_endings=None,
        break_long_words=None, drop_whitespace=None, break_on_hyphens=None,
        tabsize=None, placeholder=None
    ))]
    fn shorten(
        text: &str,
        width: usize,
        initial_indent: Option<&str>,
        subsequent_indent: Option<&str>,
        expand_tabs: Option<bool>,
        replace_whitespace: Option<bool>,
        fix_sentence_endings: Option<bool>,
        break_long_words: Option<bool>,
        drop_whitespace: Option<bool>,
        break_on_hyphens: Option<bool>,
        tabsize: Option<u8>,
        placeholder: Option<&str>,
    ) -> PyResult<String> {
        let _ = fix_sentence_endings;
        let config = make_config(
            width, initial_indent, subsequent_indent, expand_tabs, replace_whitespace,
            break_long_words, drop_whitespace, break_on_hyphens, tabsize, None, placeholder,
        );
        textwrap_rs::shorten(text, &config).map_err(|e| PyValueError::new_err(e.to_string()))
    }
}
