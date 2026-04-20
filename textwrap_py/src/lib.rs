mod constants;
mod errors;
mod textwrapper;

#[pyo3::pymodule]
mod textwrap2 {
    use crate::textwrapper::TextWrapper;
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyFunction;
    use textwrap_rs;
    use textwrap_rs::splitlines::SplitLines;

    #[pymodule_init]
    fn init_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_class::<TextWrapper>()?;
        Ok(())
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

    /// Add prefix to the beginning of selected lines in text.
    #[pyfunction(signature = (text, width))]
    fn wrap(text: &str, width: Option<usize>) -> PyResult<Vec<String>> {
        let width = width.unwrap_or(70);
        textwrap_rs::wrap(
            text, &textwrap_rs::config::Config::default().width(width)
        ).map_err(|e| PyValueError::new_err(format!("{e}")))
    }
}
