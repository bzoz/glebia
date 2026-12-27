//! Angielski. Gra sklada napisy po polsku, a dopiero rysowanie tlumaczy gotowy napis wedlug tabeli `lang/en.txt`.
//! Wiersz tabeli to `polski => angielski`; `{}` pasuje do dowolnego kawalka, ktory sam da sie przetlumaczyc,
//! a po angielsku mozna podac numer kawalka, na przyklad `{1}`, gdy zmienia sie kolejnosc.

use std::{collections::HashMap, sync::OnceLock};

struct Rule { pieces: Vec<&'static str>, to: &'static str, weight: usize }
struct Table { exact: HashMap<&'static str, &'static str>, rules: Vec<Rule> }

/// Pary z tabeli, do testow i do budowy slownika.
pub fn pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("lang/en.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(" => ")).map(|(a, b)| (a.trim(), b.trim()))
}
fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let (mut exact, mut rules) = (HashMap::new(), vec![]);
        for (a, b) in pairs() {
            if a.contains("{}") { let pieces: Vec<_> = a.split("{}").collect(); rules.push(Rule { weight: pieces.iter().map(|p| p.len()).sum(), pieces, to: b }) } else { exact.insert(a, b); }
        }
        // Najpierw szablony, w ktorych najwiecej jest stalego tekstu.
        rules.sort_by_key(|r| std::cmp::Reverse(r.weight));
        Table { exact, rules }
    })
}

/// Przecinek dziesietny na kropke, a odstep co trzy cyfry na przecinek.
fn digits(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let near = |i: usize| i > 0 && i + 1 < c.len() && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit();
    c.iter().enumerate().map(|(i, &q)| match q { ',' if near(i) => '.', '\u{a0}' if near(i) => ',', _ => q }).collect()
}
fn plain(s: &str) -> bool { !s.chars().any(char::is_alphabetic) }

/// Zapamietane kawalki jednego napisu: bez tego te same proby powtarzalyby sie wykladniczo.
type Memo<'a> = HashMap<&'a str, Option<String>>;

/// Czy stale kawalki szablonu w ogole wystepuja w napisie po kolei.
fn likely(pieces: &[&str], s: &str) -> bool {
    let Some((last, mid)) = pieces.split_last() else { return true };
    let mut rest = s;
    for p in mid { match rest.find(p) { Some(k) => rest = &rest[k + p.len()..], None => return false } }
    rest.ends_with(last)
}
/// Dopasowuje reszte szablonu; oddaje przetlumaczone kawalki.
fn fit<'a>(pieces: &[&str], s: &'a str, out: &mut Vec<String>, memo: &mut Memo<'a>) -> bool {
    let Some((next, rest)) = pieces.split_first() else { return s.is_empty() };
    if !likely(pieces, s) { return false }
    let mut from = 0;
    while from <= s.len() {
        let Some(k) = (if rest.is_empty() { s[from..].ends_with(next).then(|| s.len() - next.len()) } else { s[from..].find(next).map(|k| from + k) }) else { return false };
        if let Some(t) = part(&s[..k], memo) {
            out.push(t);
            if fit(rest, &s[k + next.len()..], out, memo) { return true }
            out.pop();
        }
        if rest.is_empty() { return false }
        from = k + s[k..].chars().next().map_or(1, char::len_utf8);
    }
    false
}
fn fill(to: &str, got: &[String]) -> String {
    let (mut out, mut n, mut rest) = (String::new(), 0, to);
    while let Some((a, b)) = rest.split_once('{') {
        let (i, b) = b.split_once('}').expect("klamra");
        out.push_str(a);
        out.push_str(&got[i.parse().unwrap_or(n)]);
        (n, rest) = (n + 1, b);
    }
    out + rest
}

/// Angielski napis albo `None`, gdy tabela go nie zna.
pub fn english(s: &str) -> Option<String> {
    // Samouczek skleja liczbe z jednostka, zeby nie lamac miedzy nimi wiersza.
    let c: Vec<char> = s.chars().collect();
    let glued = |i: usize| c[i] == '\u{a0}' && !c.get(i + 1).is_some_and(|q| q.is_ascii_digit());
    if (0..c.len()).any(glued) {
        let loose: String = (0..c.len()).map(|i| if glued(i) { ' ' } else { c[i] }).collect();
        return whole(&loose, &mut Memo::new()).map(|q| glue(&q));
    }
    whole(s, &mut Memo::new())
}
/// Jedno albo kilka zdan: najdluzszy znany poczatek i reszta.
fn whole<'a>(s: &'a str, memo: &mut Memo<'a>) -> Option<String> {
    if let Some(q) = part(s, memo) { return Some(q) }
    let ends: Vec<usize> = s.char_indices().filter(|&(i, c)| c == ' ' && s[..i].ends_with(['.', '!', '?', ':'])).map(|q| q.0).collect();
    ends.into_iter().rev().find_map(|i| { let a = part(&s[..i], memo)?; Some(format!("{a} {}", whole(&s[i + 1..], memo)?)) })
}
/// Napis z tabeli, liczba z jednostka albo szablon.
fn part<'a>(s: &'a str, memo: &mut Memo<'a>) -> Option<String> {
    let t = s.trim_matches(' ');
    if plain(t) { return Some(digits(s)) }
    if t.len() != s.len() { let k = s.len() - s.trim_start_matches(' ').len(); return part(t, memo).map(|q| format!("{}{q}{}", &s[..k], &s[k + t.len()..])) }
    let dict = table();
    if let Some(q) = dict.exact.get(t) { return Some(q.to_string()) }
    if let Some(q) = memo.get(t) { return q.clone() }
    let found = dict.rules.iter().find_map(|r| {
        let rest = t.strip_prefix(r.pieces[0])?;
        let mut got = vec![];
        fit(&r.pieces[1..], rest, &mut got, memo).then(|| fill(r.to, &got))
    }).or_else(|| {
        // Liczba z jednostkami: kazde slowo osobno.
        if !t.contains(|c: char| c.is_ascii_digit()) { return None }
        let words: Option<Vec<String>> = t.split(' ').map(|w| if plain(w) { Some(digits(w)) } else { dict.exact.get(w).map(|q| q.to_string()) }).collect();
        words.map(|w| w.join(" "))
    });
    memo.insert(t, found.clone());
    found
}
/// Twardy odstep po liczbie.
pub fn glue(t: &str) -> String {
    let mut digit = false;
    t.chars().map(|c| { let q = if c == ' ' && digit { '\u{a0}' } else { c }; digit = c.is_ascii_digit(); q }).collect()
}
