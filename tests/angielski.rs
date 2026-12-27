//! Wersja angielska: kazdy napis gry jest w tabeli, a na ekranach nie zostaje nic po polsku.
use glebia::{app::*, lang::*, model::{order::*, report::*, trial::*, *}, ui::Input};
use std::collections::HashSet;

/// Napisy, ktorych gracz nie widzi w grze.
const HIDDEN: [&str; 17] = ["dzwiek: ", "od nowa", "{} Stuknij Od nowa", "dzień {},", "palec oderwany", "dwa razy dalej to", "Uchwyt długości", "Uchwyt średnicy", "nieznane polecenie {}", "petla okna", "Barlow", "glebia-", "{}. {}", "{} {}", "tylko {}", "Vulkan!", "WebGPU:"];

fn shape(t: &str) -> String {
    let (mut out, mut rest) = (String::new(), t);
    while let Some((a, b)) = rest.split_once('{') { out.push_str(a); out.push_str("{}"); rest = b.split_once('}').map_or("", |q| q.1) }
    out + rest
}
fn literals(t: &str) -> Vec<String> {
    let mut out = vec![];
    for l in t.lines().filter(|l| !l.trim_start().starts_with("//")) {
        let (mut on, mut skip, mut now) = (false, false, String::new());
        for c in l.chars() {
            if skip { skip = false; if on { now.push(c) } continue }
            match c { '\\' => { skip = true; if on { now.push(c) } } '"' => { if on { out.push(std::mem::take(&mut now)) } on = !on } _ if on => now.push(c), _ => {} }
        }
    }
    out
}
fn sources(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() { if !p.ends_with("bin") { sources(&p, out) } } else if p.extension().is_some_and(|e| e == "rs") && !p.ends_with("lang.rs") { out.push(p) }
    }
}
#[test]
fn kazdy_napis_jest_w_tabeli() {
    let keys: HashSet<&str> = pairs().map(|p| p.0).collect();
    let (mut files, mut bad, mut seen) = (vec![], vec![], 0);
    sources(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")), &mut files);
    for f in files {
        for t in literals(&std::fs::read_to_string(&f).unwrap()) {
            let q = shape(&t);
            let q = q.trim();
            let polish = q.chars().any(|c| "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ".contains(c));
            let words = q.replace("{}", "").chars().filter(|c| c.is_alphabetic()).count() > 1 && (q.contains(' ') || q.starts_with(char::is_uppercase));
            if !(polish || words) || q == "Odpal" || HIDDEN.iter().any(|h| q.starts_with(h)) { continue }
            seen += 1;
            // Napis zlozony ze znanych czesci tez jest dobry.
            if !keys.contains(q) && english(&q.replace("{}", "7")).is_none() { bad.push(format!("{}: {q}", f.file_name().unwrap().to_string_lossy())) }
        }
    }
    assert!(seen > 400, "{seen}");
    assert!(bad.is_empty(), "{} bez tłumaczenia:\n{}", bad.len(), bad.join("\n"));
}
#[test]
fn tabela_jest_porzadna() {
    let mut keys = HashSet::new();
    for (a, b) in pairs() {
        assert!(keys.insert(a), "dwa razy: {a}");
        assert!(!b.chars().any(|c| "ąćęłńóśźż".contains(c)) || b == "Głębia", "{b}");
        assert_eq!(a.matches("{}").count(), b.matches('{').count(), "{a}");
        // Liczby w tresci sa te same, z kropka zamiast przecinka.
        let nums = |t: &str| { let mut q: Vec<String> = t.split(|c: char| !c.is_ascii_digit() && c != '.').map(|w| w.trim_matches('.').to_string()).filter(|w| !w.is_empty()).collect(); q.sort(); q };
        if !b.contains("{1}") && !b.contains("{2}") { assert_eq!(nums(&english(a).unwrap_or_else(|| a.replace(',', "."))), nums(b), "{a}") }
    }
}
#[test]
fn liczby_i_zdania() {
    for (a, b) in [
        ("7\u{a0}000,5 t", "7,000.5 t"), ("5 strzałów", "5 shots"), ("−3,2 m", "−3.2 m"), ("12 w.", "12 kn"), ("1. Korek", "1. Cork"),
        ("Zawiśnie rufą w dół o 1,5°.", "It will hang stern down by 1.5°."),
        ("Okręt jest za ciężki o 12 t.", "The boat is 12 t too heavy."),
        ("Pokrywa na 25 m", "Hatch at 25 m"),
        ("Budżet 825 mln, oszczędnie do 650, Twój rekord 767", "Budget 825 M, thrifty up to 650, your record 767"),
        ("Nie schodź poniżej 140 m albo na 150 m daj 22 mm.", "Stay above 140 m, or use 22 mm for 150 m."),
        ("Awaria: stery zacięły się na zanurzanie. Im szybciej płyniesz, tym mocniej ciągną w dół. Naprawa potrwa jeszcze 5 s.", "Breakdown: the planes jammed in a dive. The faster you go, the harder they pull you down. The repair will take another 5 s."),
    ] { assert_eq!(english(a).as_deref(), Some(b), "{a}") }
    assert_eq!(english("Nieznany napis"), None);
}

fn frames(a: &mut App, n: usize) { for size in [[1920.0, 1080.0], [844.0, 390.0], [390.0, 844.0]] { for _ in 0..n { a.frame(&Input::default(), size[0], size[1], 0.03); } } }
fn missing(a: &App) -> Vec<String> { a.untold() }
/// Wszystkie ekrany, zadania, czesci okretu, awarie, wyniki i raporty.
#[test]
fn ekrany_sa_po_angielsku() {
    let mut a = App::new();
    a.speak(true);
    for q in &mut a.learned { *q = true }
    let mut bad = HashSet::new();
    for (i, o) in ALL.iter().enumerate() { for spoil in 0..4 {
        let mut p = o.starter();
        if spoil == 1 { p.boat.hull.plate = 0.014; p.boat.hull.length *= 1.2 }
        if spoil == 2 { p.boat.hull.length *= 0.7 }
        a.open(p);
        a.take(Some(i));
        for t in [Tab::Orders, Tab::Design, Tab::Rocket] { a.go(t); frames(&mut a, 2) }
        a.go(Tab::Design);
        for part in a.sheet.parts.iter().map(|p| p.owner).collect::<Vec<_>>() { a.pick(Some(part)); frames(&mut a, 1) }
        a.go(Tab::Trial);
        for e in [Trouble::Planes, Trouble::Lid(0), Trouble::Breach(0)] {
            let v = a.trial.as_mut().unwrap();
            if spoil == 3 { v.t.strike(e) }
            v.aim_depth = [0.0, 60.0, 300.0, 40.0][spoil];
            v.t.orders.depth = v.aim_depth;
            v.t.orders.speed = [0.0, 20.0, 5.0, 8.0][spoil] * KNOT;
            for k in 0..40 {
                let v = a.trial.as_mut().unwrap();
                if k == 12 { v.t.salvo() }
                for _ in 0..20 { v.t.step(0.5); if let Some(r) = &mut v.run { r.update(&v.t) } }
                let r = Report::of(&v.t, v.run.as_ref());
                for q in [&r.why, &r.hint] { if english(q).is_none() { bad.insert(q.clone()); } }
                for s in &r.shots { if english(&s.text).is_none() { bad.insert(s.text.clone()); } }
                a.frame(&Input::default(), 1920.0, 1080.0, 0.03);
            }
            frames(&mut a, 1);
        }
    } }
    bad.extend(missing(&a));
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Po angielsku klatka nie moze trwac zauwazalnie dluzej: najgorszy napis tlumaczy sie szybko.
#[test]
fn tlumaczenie_jest_szybkie() {
    let all: Vec<String> = pairs().map(|p| p.0.replace("{}", "7,5")).collect();
    english("rozgrzewka");
    let mut worst = (0.0, "");
    for q in &all { let t = std::time::Instant::now(); english(q); let d = t.elapsed().as_secs_f64(); if d > worst.0 { worst = (d, q) } }
    println!("najgorszy: {:.2} ms {}", worst.0 * 1e3, worst.1);
    assert!(worst.0 < 0.02, "{worst:?}");
}
