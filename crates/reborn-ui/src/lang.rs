//! UI translation: English texts are looked up in a table and drawn in another language.
//!
//! The one place texts are translated is where they are measured and drawn (`text.rs`, `canvas.rs`), so
//! a screen is written once, in English, and the callers know nothing about the language.
//!
//! A language is a file of `English<TAB>translation` lines, `code.tsv`, with a `# Name: Français`
//! line to say how it is called. None is compiled into the player: the files are read from the folder
//! that ships with it and from `Languages` on the storage (see `app/reborn/src/lang_files.rs`), and
//! each shows up in the Language setting by its name. `assets/languages/template.tsv` lists every text.
//!
//! A text is found as written, or as its upper-case form (a heading drawn in capitals), or by its
//! shape with each number replaced by `{}` ("24 songs" is "{} songs"), or piece by piece when it is
//! made of parts joined by `·` or `›` ("Jazz · 2 of 4"). A text with no entry is shown unchanged, so
//! a half-finished file is safe to use. English is no file at all: every text is as written.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

type Table = HashMap<String, String>;

/// A language that can be chosen. Its table lives as long as the player runs: a file is read a few
/// times per session and a table is replaced only when its text changed.
struct Pack {
    code: String,
    name: String,
    /// The file's text, to tell whether a rescan found it changed.
    text: String,
    table: &'static Table,
}

impl Pack {
    fn new(code: &str, text: &str) -> Self {
        Self {
            code: code.to_owned(),
            name: pack_name(text).unwrap_or_else(|| code.to_owned()),
            text: text.to_owned(),
            table: Box::leak(Box::new(parse(text))),
        }
    }
}

#[derive(Default)]
struct State {
    packs: Vec<Pack>,
    /// The code of the language in use ("" is English) and its table.
    code: String,
    active: Option<&'static Table>,
}

fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(State::default()))
}

/// The name a language file gives itself on a `# Name: ...` line before its first entry.
fn pack_name(text: &str) -> Option<String> {
    text.lines()
        .take_while(|l| l.starts_with('#'))
        .find_map(|l| l.trim_start_matches('#').trim().strip_prefix("Name:"))
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
}

/// Chooses the language of every text measured and drawn from now on, by its code ("" is English).
/// `REBORN_LANG=fr` forces a language whatever the setting says, for the preview renders.
pub fn set(code: &str) {
    static FORCED: OnceLock<Option<String>> = OnceLock::new();
    let forced = FORCED.get_or_init(|| std::env::var("REBORN_LANG").ok());
    let code = forced.as_deref().unwrap_or(code);
    let state = state();
    if state.read().is_ok_and(|s| s.code == code) {
        return;
    }
    if let Ok(mut s) = state.write() {
        let table = s.packs.iter().find(|p| p.code == code).map(|p| p.table);
        s.code = code.to_owned();
        s.active = table;
    }
}

/// Makes the languages found in files (code, text) choosable. A later file with the same code
/// replaces an earlier one; a file already known and unchanged is kept as it is. The language in use
/// is looked up again, as its file may have come or gone.
pub fn install(files: &[(String, String)]) {
    let Ok(mut s) = state().write() else { return };
    let mut packs: Vec<Pack> = vec![];
    for (code, text) in files {
        packs.retain(|p| p.code != *code);
        match s
            .packs
            .iter()
            .position(|old| old.code == *code && old.text == *text)
        {
            // Unchanged: keep the table already made rather than making another.
            Some(at) => packs.push(s.packs.swap_remove(at)),
            None => packs.push(Pack::new(code, text)),
        }
    }
    packs.sort_by_key(|p| p.name.to_lowercase());
    s.packs = packs;
    let table = s.packs.iter().find(|p| p.code == s.code).map(|p| p.table);
    s.active = table;
}

/// The codes that can be chosen, English ("") first, then the others by name.
fn codes() -> Vec<String> {
    let mut codes = vec![String::new()];
    if let Ok(s) = state().read() {
        codes.extend(s.packs.iter().map(|p| p.code.clone()));
    }
    codes
}

/// The name of the language with this code, in that language ("English" for none).
pub fn label(code: &str) -> String {
    if code.is_empty() {
        return "English".to_owned();
    }
    state()
        .read()
        .ok()
        .and_then(|s| {
            s.packs
                .iter()
                .find(|p| p.code == code)
                .map(|p| p.name.clone())
        })
        .unwrap_or_else(|| code.to_owned())
}

/// The code after `code`, as one press on the Language row steps through the choices. A code whose
/// file is gone steps to English.
pub fn next(code: &str) -> String {
    next_in(&codes(), code)
}

fn next_in(codes: &[String], code: &str) -> String {
    let at = codes.iter().position(|c| c == code).unwrap_or(0);
    codes[(at + 1) % codes.len()].clone()
}

/// The table of the language in use, if it is not English.
fn table() -> Option<&'static Table> {
    state().read().ok()?.active
}

/// Every entry twice, as written and in capitals, so a lookup never builds a string.
fn parse(text: &str) -> Table {
    let mut table = Table::new();
    for line in text.lines() {
        let Some((english, translated)) = line.split_once('\t') else {
            continue;
        };
        // A line left blank in a half-finished file keeps the English text rather than hiding it.
        if line.starts_with('#') || english.is_empty() || translated.trim().is_empty() {
            continue;
        }
        table.insert(english.to_owned(), translated.to_owned());
        table
            .entry(english.to_uppercase())
            .or_insert_with(|| translated.to_uppercase());
    }
    table
}

/// `text` in the chosen language, or as it is.
pub fn tr(text: &str) -> Cow<'_, str> {
    let Some(table) = table() else {
        return Cow::Borrowed(text);
    };
    if let Some(found) = whole(table, text).or_else(|| in_parts(table, text)) {
        return found;
    }
    note_missing(text);
    Cow::Borrowed(text)
}

/// With `REBORN_LANG_MISSES=file`, every text drawn without an entry is written to that file, once, so
/// a preview run lists what is left to translate.
fn note_missing(text: &str) {
    use std::io::Write;
    use std::sync::Mutex;
    static LOG: OnceLock<Option<Mutex<(std::fs::File, std::collections::HashSet<String>)>>> =
        OnceLock::new();
    let log = LOG.get_or_init(|| {
        let path = std::env::var_os("REBORN_LANG_MISSES")?;
        let file = std::fs::File::create(path).ok()?;
        Some(Mutex::new((file, Default::default())))
    });
    let Some(log) = log else { return };
    if !text.chars().any(char::is_alphabetic) {
        return;
    }
    if let Ok(mut log) = log.lock() {
        if log.1.insert(text.to_owned()) {
            let _ = writeln!(log.0, "{}", text.replace('\n', " "));
        }
    }
}

/// The entry for `text` as written, or for its shape with the numbers put back.
fn whole<'a>(table: &'a Table, text: &'a str) -> Option<Cow<'a, str>> {
    if let Some(found) = table.get(text) {
        return Some(Cow::Borrowed(found.as_str()));
    }
    numbered(table, text).map(Cow::Owned)
}

/// A text made of parts joined by `·` or `›` ("2 albums · 6 songs"): each part that has an entry is
/// translated, the spaces around it and the joints stay.
fn in_parts(table: &Table, text: &str) -> Option<Cow<'static, str>> {
    if !text.contains(['·', '›']) {
        return None;
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut changed = false;
    let mut start = 0;
    let ends = text
        .char_indices()
        .filter(|(_, c)| matches!(*c, '·' | '›'))
        .map(|(i, c)| (i, Some(c)))
        .chain(std::iter::once((text.len(), None)));
    for (end, joint) in ends {
        let part = &text[start..end];
        let core = part.trim();
        let lead = &part[..part.len() - part.trim_start().len()];
        out.push_str(lead);
        match whole(table, core) {
            Some(found) if !core.is_empty() => {
                out.push_str(&found);
                changed = true;
            }
            _ => out.push_str(core),
        }
        out.push_str(&part[lead.len() + core.len()..]);
        if let Some(joint) = joint {
            out.push(joint);
            start = end + joint.len_utf8();
        }
    }
    changed.then_some(Cow::Owned(out))
}

/// Where the number that starts at `start` ends: digits, then `.digits` for a decimal or a version
/// ("3.2", "9.3.43"), and a space and three digits for thousands ("5 406"; the screens group with a
/// no-break space).
fn number_end(bytes: &[u8], start: usize) -> usize {
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut i = start;
    while digit(i) {
        i += 1;
    }
    loop {
        let space = match (bytes.get(i), bytes.get(i + 1)) {
            (Some(b' '), _) => 1,
            (Some(0xC2), Some(0xA0)) => 2,
            _ => 0,
        };
        if bytes.get(i) == Some(&b'.') && digit(i + 1) {
            i += 1;
            while digit(i) {
                i += 1;
            }
        } else if space > 0
            && digit(i + space)
            && digit(i + space + 1)
            && digit(i + space + 2)
            && !digit(i + space + 3)
        {
            i += space + 3;
        } else {
            return i;
        }
    }
}

/// A text with numbers in it ("24 songs", "3 of 12"): its entry with `{}` for each number, with the
/// numbers put back in order.
fn numbered(table: &Table, text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    if text.len() > 400 || !bytes.iter().any(u8::is_ascii_digit) {
        return None;
    }
    let mut shape = String::with_capacity(text.len());
    let mut numbers: Vec<&str> = Vec::new();
    let (mut i, mut kept) = (0, 0);
    while i < bytes.len() {
        let starts_number = bytes[i].is_ascii_digit()
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'v');
        if starts_number {
            let end = number_end(bytes, i);
            shape.push_str(&text[kept..i]);
            shape.push_str("{}");
            numbers.push(&text[i..end]);
            kept = end;
            i = end;
        } else {
            i += 1;
        }
    }
    shape.push_str(&text[kept..]);
    let mut out = String::with_capacity(text.len() + 8);
    let mut numbers = numbers.into_iter();
    for (i, part) in table.get(&shape)?.split("{}").enumerate() {
        if i > 0 {
            out.push_str(numbers.next()?);
        }
        out.push_str(part);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        parse(
            "{} songs\t{} titres\n{} GB free\t{} Go libres\n{} of {}\t{} sur {}\n\
             Albums\tAlbums\nSystem\tSystème\nAbout\tÀ propos\nRecently added\tAjouts récents\n",
        )
    }

    #[test]
    fn numbers_move_to_the_translated_shape_and_capitals_follow() {
        let t = table();
        assert_eq!(numbered(&t, "24 songs").as_deref(), Some("24 titres"));
        assert_eq!(numbered(&t, "24 albums"), None);
        assert_eq!(
            numbered(&t, "3.2 GB free").as_deref(),
            Some("3.2 Go libres")
        );
        assert_eq!(numbered(&t, "5 406 songs").as_deref(), Some("5 406 titres"));
        assert_eq!(
            numbered(&t, "5\u{a0}406 songs").as_deref(),
            Some("5\u{a0}406 titres")
        );
        assert_eq!(
            t.get("RECENTLY ADDED").map(String::as_str),
            Some("AJOUTS RÉCENTS")
        );
    }

    #[test]
    fn parts_joined_by_a_dot_or_an_arrow_are_translated_one_by_one() {
        let t = table();
        let got = in_parts(&t, "Jazz  ·  2 of 4 · 3 songs").unwrap();
        assert_eq!(got, "Jazz  ·  2 sur 4 · 3 titres");
        assert_eq!(
            in_parts(&t, "System › About").unwrap(),
            "Système › À propos"
        );
        assert!(in_parts(&t, "Jazz · Folk").is_none());
        assert!(in_parts(&t, "no joint").is_none());
    }

    #[test]
    fn digits_inside_a_word_are_not_a_number() {
        assert_eq!(numbered(&table(), "Y2Linux 1 songs"), None);
    }

    #[test]
    fn a_blank_translation_keeps_the_english_text() {
        let t = parse("Albums\t\nSystem\t  \nAbout\tÀ propos\n");
        assert!(!t.contains_key("Albums") && !t.contains_key("System"));
        assert_eq!(t.get("About").map(String::as_str), Some("À propos"));
    }

    #[test]
    fn a_file_names_itself() {
        assert_eq!(
            pack_name("# Name: Deutsch\nA\tB\n").as_deref(),
            Some("Deutsch")
        );
        assert_eq!(pack_name("# English<TAB>French\n# Name:  \n"), None);
        assert_eq!(pack_name("A\tB\n# Name: Late\n"), None);
    }

    #[test]
    fn the_shipped_french_file_names_itself_and_parses() {
        let text = include_str!("../../../assets/languages/fr.tsv");
        assert_eq!(pack_name(text).as_deref(), Some("Français"));
        assert_eq!(
            parse(text).get("Settings").map(String::as_str),
            Some("Réglages")
        );
    }

    #[test]
    fn the_language_row_steps_through_english_then_each_file_and_back() {
        let codes: Vec<String> = ["", "de", "fr"].map(String::from).into();
        assert_eq!(next_in(&codes, ""), "de");
        assert_eq!(next_in(&codes, "de"), "fr");
        assert_eq!(next_in(&codes, "fr"), "");
        // A saved language whose file is gone: one press goes to the first file, as from English.
        assert_eq!(next_in(&codes, "xx"), "de");
    }
}
