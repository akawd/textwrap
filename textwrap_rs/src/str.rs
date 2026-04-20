#[allow(unused)]
/// Заменяет TABs на пробелы с учетом границ слов.
/// https://docs.python.org/3/library/stdtypes.html#str.expandtabs
pub fn expand_tabs(text: &str, tabsize: u8) -> Vec<u8> {

    let mut result: Vec<u8> = Vec::with_capacity(text.len());
    // Результирующая строка, очевидно, может быть длиннее исходной.
    // Когда TAB меняется на пробелы, то результирующая строка становится
    // длиннее исходной ("убегает вперед"). `shift` помогает определить
    // нужное число пробелов с учетом этого "убегания".
    let mut shift: usize = 0;
    // Длина последнего обработанного слова.
    let mut column_length: usize = 0;
    for (index, byte) in text.as_bytes().iter().enumerate() {
        match byte {
            b'\t' => {
                if tabsize == 0 {
                    // В этом случае просто убираем все TAB'ы.
                    continue;
                }
                column_length = index + shift - column_length;
                let space_count = tabsize as usize - column_length % tabsize as usize;
                for _ in 0..space_count {
                    result.push(b' ')
                }
                // -1 потому что \t при замене один пробел встает на место \t.
                shift += space_count - 1;
                column_length = result.len()
            }
            b'\n' | b'\r' => {
                result.push(*byte);
                column_length = result.len();
            }
            _ => result.push(*byte),
        }
    }
    result
}

// todo: сейчас это не translate а clear.
pub fn translate(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .map(|b| {
            match b {
                // https://github.com/python/cpython/Lib/textwrap.py#L69
                b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c' => 32,
                _ => *b,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tets_expand_tabs() {
        assert_eq!(expand_tabs("test", 8), b"test");
        assert_eq!(expand_tabs("foo\tbar\t\n", 4), b"foo bar \n");
        assert_eq!(expand_tabs("foo\tbar\t\t\n", 5), b"foo  bar       \n");
        assert_eq!(
            expand_tabs("fooqwerty\tbar\t\n", 5),
            b"fooqwerty bar  \n"
        );

        // Тесты из https://docs.python.org/3/library/stdtypes.html#str.expandtabs
        assert_eq!(
            expand_tabs("01\t012\t0123\t01234", 8),
            b"01      012     0123    01234"
        );
        assert_eq!(
            expand_tabs("01\t012\t0123\t01234", 4),
            b"01  012 0123    01234"
        );
        assert_eq!(
            expand_tabs("01\t012\n0123\t01234", 4),
            b"01  012\n0123    01234"
        );

        // Сброс колонки после \n и \r
        assert_eq!(expand_tabs("ab\n\t", 4), b"ab\n    ");
        assert_eq!(expand_tabs("\t\n\t", 4), b"    \n    ");
        assert_eq!(expand_tabs("ab\r\t", 4), b"ab\r    ");

        // tabsize=0 убирает все табуляции
        assert_eq!(expand_tabs("foo\tbar", 0), b"foobar");
    }
}
