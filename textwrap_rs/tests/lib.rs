use textwrap_rs::{dedent, indent, shorten, fill, config::{Config}};

mod tests {
    use super::*;

    #[test]
    fn test_dedent() {
        assert_eq!(dedent(""), "");
        assert_eq!(dedent("foo"), "foo");
        assert_eq!(dedent("  foo\n  bar\n"), "foo\nbar\n");
        assert_eq!(dedent("  foo\n   bar\n"), "foo\n bar\n");
        assert_eq!(dedent("\t  foo\n\t   bar\n"), "foo\n bar\n");
        assert_eq!(dedent("foo\n bar\n  qwerty\n"), "foo\n bar\n  qwerty\n");
        assert_eq!(dedent("\n bar\n  qwerty\n"), "\nbar\n qwerty\n");
    }

    #[test]
    fn test_shorten() {
        // Tests from https://github.com/python/cpython/blob/606e496dd6e2ace298532da200169124c26ae0f2/Lib/textwrap.py#L408
        assert_eq!(shorten("Hello  world!", &Config::default().width(12)).unwrap(), "Hello world!");
        assert_eq!(shorten("Hello  world!", &Config::default().width(11)).unwrap(), "Hello [...]");
    }

    #[test]
    fn test_fill() {
        let text = concat!(
        "The standard Lorem Ipsum passage, used since the 1500s:\n",
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit,\n",
        "sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\n",
        );
        let expected = concat!(
        "The standard Lorem\n",
        "Ipsum passage, used\n",
        "since the 1500s:\n",
        "Lorem ipsum dolor\n",
        "sit amet,\n",
        "consectetur\n",
        "adipiscing elit, sed\n",
        "do eiusmod tempor\n",
        "incididunt ut labore\n",
        "et dolore magna\n",
        "aliqua."
        );
        assert_eq!(fill(text, &Config::default().width(20)).unwrap(), expected);
    }

    #[test]
    fn test_indent() {
        let text = concat!(
            "The standard Lorem Ipsum passage, used since the 1500s:\n",
            "Lorem ipsum dolor sit amet, consectetur adipiscing elit,\n",
            "sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\n",
        );
        let expected = concat!(
            "--- The standard Lorem Ipsum passage, used since the 1500s:\n",
            "--- Lorem ipsum dolor sit amet, consectetur adipiscing elit,\n",
            "--- sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.\n",
        );
        assert_eq!(indent(text, "--- "), expected);
    }

}