
#[derive(Clone)]
pub struct Config {
    pub(crate) width: usize,
    pub(crate) initial_indent: String,
    pub(crate) subsequent_indent: String,
    pub(crate) drop_whitespace: bool,
    pub(crate) break_long_words: bool,
    pub(crate) break_on_hyphens: bool,
    pub(crate) placeholder: String,
    pub(crate) tabsize: u8,
    pub(crate) expand_tabs: bool,
    pub(crate) replace_whitespace: bool,
    pub(crate) max_lines: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            width: 70,
            initial_indent: "".to_string(),
            subsequent_indent: "".to_string(),
            drop_whitespace: true,
            break_long_words: true,
            break_on_hyphens: true,
            placeholder: " [...]".to_string(),
            tabsize: 8,
            expand_tabs: true,  // TODO: проверить дефолтные значения.
            replace_whitespace: true,
            max_lines: None
        }
    }
}

impl Config {

    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn initial_indent(mut self, initial_indent: &str) -> Self {
        self.initial_indent = initial_indent.to_string();
        self
    }

    pub fn subsequent_indent(mut self, subsequent_indent: &str) -> Self {
        self.subsequent_indent = subsequent_indent.to_string();
        self
    }

    pub fn drop_whitespace(mut self, drop_whitespace: bool) -> Self {
        self.drop_whitespace = drop_whitespace;
        self
    }

    pub fn break_long_words(mut self, break_long_words: bool) -> Self {
        self.break_long_words = break_long_words;
        self
    }

    pub fn break_on_hyphens(mut self, break_on_hyphens: bool) -> Self {
        self.break_on_hyphens = break_on_hyphens;
        self
    }

    pub fn expand_tabs(mut self, expand_tabs: bool) -> Self {
        self.expand_tabs = expand_tabs;
        self
    }

    pub fn replace_whitespace(mut self, replace_whitespace: bool) -> Self {
        self.replace_whitespace = replace_whitespace;
        self
    }

    pub fn placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_string();
        self
    }

    pub fn tabsize(mut self, tabsize: u8) -> Self {
        self.tabsize = tabsize;
        self
    }

    pub fn max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines);
        self
    }

}