//! The application's words, found in a calculation.

use crate::Words;

/// The longest of `words` that begins `text`: its length there, and the
/// symbols it stands for.
pub(super) fn spoken<'a>(text: &str, words: &Words<'a>) -> Option<(usize, &'a str)> {
    words
        .iter()
        .filter_map(|(written, symbols)| Some((length_of(written, text)?, *symbols)))
        .max_by_key(|(length, _)| *length)
}

/// How long `written` is at the start of `text`, with any spaces, and in
/// any case but for a letter alone, when no other follows it.
fn length_of(written: &str, text: &str) -> Option<usize> {
    // `j` may be a day, never `J`.
    let letter = written.chars().count() == 1;
    let mut rest = text;
    for (at, part) in written.split_whitespace().enumerate() {
        if at > 0 {
            rest = rest.strip_prefix(char::is_whitespace)?.trim_start();
        }
        let mut letters = rest.chars();
        for wanted in part.chars() {
            let found = letters.next()?;
            let same = found == wanted || !letter && found.to_lowercase().eq(wanted.to_lowercase());
            same.then_some(())?;
        }
        rest = letters.as_str();
    }
    let word = written.trim_end().ends_with(char::is_alphabetic);
    // `log` does not begin `log10`.
    let ends = !(word && rest.starts_with(|c: char| super::is_letter(c) || c.is_ascii_digit()));
    (ends && rest.len() < text.len()).then(|| text.len() - rest.len())
}
