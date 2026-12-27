//! Zadania: lista zamowien, cele na zywo w czasie proby i karta z wynikiem.

use super::{lesson, trial::View};
use crate::app::{App, Tab};
use crate::model::{boat::Owner, order::*, report::Report};
use crate::paint::{alpha, hex, Col, Weight::*};
use crate::ui::*;

const GOLD: u32 = 0xE9B63A;

/// Kolko celu: puste, wypelniane postepem albo z ptaszkiem.
pub fn tick(u: &mut Ui, x: f32, y: f32, r: f32, s: &State) {
    u.p.disc(x, y, r, if s.done() { GREEN } else { u.l.edge });
    if s.done() {
        for (a, b) in [([-0.42, 0.02], [-0.1, 0.36]), ([-0.1, 0.36], [0.45, -0.32])] { u.p.line([x + a[0] * r, y + a[1] * r], [x + b[0] * r, y + b[1] * r], r * 0.26, INK) }
    } else {
        u.p.disc(x, y, r * 0.72, u.l.deep);
        u.p.disc(x, y, r * 0.72 * (s.share() as f32).sqrt(), ACCENT);
    }
}
/// Trzy medale z nazwami; oddaje szerokosc.
fn medals(u: &mut Ui, x: f32, y: f32, m: Medals) -> f32 {
    let s = u.s;
    let mut at = x;
    for (n, on) in Medals::NAMES.into_iter().zip(m.all()) {
        let c: Col = if on { hex(GOLD) } else { u.l.edge };
        u.p.disc(at + 7.0 * s, y - 4.5 * s, 7.0 * s, c);
        if on { u.p.disc(at + 7.0 * s, y - 4.5 * s, 4.2 * s, hex(0xFFE08A)) }
        at = u.text(at + 19.0 * s, y, n, 13.0, if on { Medium } else { Regular }, if on { u.l.text } else { u.l.sub }) + 16.0 * s;
    }
    at - x
}

/// Samouczki nad lista zadan: po jednym wierszu.
fn lessons(a: &mut App, u: &mut Ui, x: f32, y: f32, wide: f32) -> f32 {
    let s = u.s;
    let (tx, bw) = (x + 18.0 * s, 104.0 * s);
    let inner = wide - 36.0 * s - bw - 14.0 * s - 24.0 * s;
    let next = a.learned.iter().position(|q| !q);
    // Opis ma tylko nastepny samouczek, zeby lista nie spychala zadan w dol.
    let rows: Vec<f32> = lesson::ALL.iter().enumerate().map(|(i, l)| if next == Some(i) { (30.0 + 18.0 * u.p.lines(l.brief, 13.0 * s, inner) as f32 + 12.0) * s } else { 42.0 * s }).collect();
    let high = 58.0 * s + rows.iter().sum::<f32>();
    u.p.rect(x, y, wide, high, 10.0 * s, u.l.back);
    u.p.frame(x, y, wide, high, 10.0 * s, 1.0 * s, u.l.edge);
    u.text(tx, y + 31.0 * s, "Samouczki", 18.0, Bold, u.l.text);
    let mut q = y + 48.0 * s;
    for (i, l) in lesson::ALL.iter().enumerate() {
        // Sama nazwa stoi na wysokosci srodka przycisku.
        let low = if next == Some(i) { 0.0 } else { 9.0 * s };
        tick(u, tx + 7.0 * s, q + low + 13.0 * s, 7.0 * s, &if a.learned[i] { State::Done } else { State::Todo });
        u.text(tx + 24.0 * s, q + low + 18.0 * s, l.name, 15.0, Medium, u.l.text);
        if next == Some(i) { u.p.wrap(tx + 24.0 * s, q + 37.0 * s, inner, l.brief, 13.0 * s, u.l.sub); }
        let r = [x + wide - 18.0 * s - bw, q + 6.0 * s, bw, 32.0 * s];
        if u.colored(r, if a.learned[i] { "Powtórz" } else { "Zacznij" }, next == Some(i), ACCENT, INK) { lesson::start(a, i) }
        q += rows[i];
    }
    y + high + 12.0 * s
}

/// Lista zamowien.
pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32) {
    let s = u.s;
    let b = [0.0, 54.0 * s, w, h - 54.0 * s];
    let y0 = u.pane(6, b, 0.0);
    let wide = (w - 24.0 * s).min(760.0 * s);
    let x = (w - wide) / 2.0;
    let mut y = y0 + 38.0 * s;
    u.text(x + 4.0 * s, y, "Zadania od Urzędu Prób", 21.0, Bold, u.l.text);
    // Przycisk nazywa jezyk, na ktory przelacza.
    let r = [x + wide - 84.0 * s, y - 23.0 * s, 84.0 * s, 32.0 * s];
    if u.button(r, if u.p.english { "Polski" } else { "English" }, false) { u.p.english = !u.p.english }
    y = u.p.wrap(x + 4.0 * s, y + 25.0 * s, wide - 8.0 * s, "Od pierwszego zanurzenia do rejsu mistrzowskiego. Każde zadanie zaliczysz różnymi okrętami.", 14.5 * s, u.l.sub) + 6.0 * s;
    y = lessons(a, u, x, y, wide);
    for (i, o) in ALL.iter().enumerate() {
        let (open, on, m) = (a.progress.open(i), a.order == Some(i), a.progress.medals(i));
        let inner = wide - 36.0 * s;
        let tx = x + 18.0 * s;
        let lines = if open { u.p.lines(o.brief, 14.5 * s, inner) } else { 0 };
        let high = if open { (62.0 + 20.0 * lines as f32 + 3.0 * 25.0 + 34.0 + 21.0 + 34.0 + 54.0) * s } else { 58.0 * s };
        u.p.rect(x, y, wide, high, 10.0 * s, if open { u.l.back } else { u.l.deep });
        u.p.frame(x, y, wide, high, 10.0 * s, if on { 2.0 } else { 1.0 } * s, if on { ACCENT } else { u.l.edge });
        u.text(tx, y + 33.0 * s, &format!("{}. {}", i + 1, o.name), 18.0, Bold, if open { u.l.text } else { u.l.sub });
        if !open {
            u.right(x + wide - 18.0 * s, y + 33.0 * s, &format!("najpierw {}", o.after.and_then(|a| ALL.iter().find(|q| q.id == a)).map_or("poprzednie", |q| q.name)), 13.0, Regular, u.l.sub);
            y += high + 12.0 * s;
            continue;
        }
        let mut q = u.p.wrap(tx, y + 58.0 * s, inner, o.brief, 14.5 * s, u.l.text) + 6.0 * s;
        for g in &o.goals {
            tick(u, tx + 7.0 * s, q - 4.5 * s, 7.0 * s, &if m.passed { State::Done } else { State::Todo });
            u.text(tx + 23.0 * s, q, g.text, 14.0, Regular, u.l.text);
            q += 25.0 * s;
        }
        let price = a.progress.best(i).map_or(String::new(), |b| format!(", Twój rekord {}", num(b, 0)));
        u.p.wrap(tx, q + 2.0 * s, inner, &format!("Budżet {} mln, oszczędnie do {}{price}", num(o.budget, 0), num(o.thrifty, 0)), 13.0 * s, u.l.sub);
        let feat = format!("Popis: {}", o.feat.text);
        let px = (13.0 * s).min(13.0 * s * inner / u.p.width(&feat, 13.0 * s, Regular).max(1.0));
        u.p.text(tx, q + 23.0 * s, &feat, px, Regular, if m.feat { GREEN } else { u.l.sub });
        medals(u, tx, q + 51.0 * s, m);
        let r = [tx, y + high - 50.0 * s, (inner - 8.0 * s) / 2.0, 38.0 * s];
        if u.button(r, if on { "Graj dalej" } else { "Weź gotowy okręt" }, true) {
            if !on { a.open(o.starter()) }
            a.take(Some(i));
        }
        let r = [r[0] + r[2] + 8.0 * s, r[1], r[2], r[3]];
        if on { if u.button(r, "Zostaw zadanie", false) { a.take(None); a.tab = Tab::Orders } } else if u.button(r, "Płyń swoim", false) { a.take(Some(i)) }
        y += high + 12.0 * s;
    }
    u.pane_end(6, b, 0.0, y);
}

/// Wymagania zadania obok tego, co okret juz ma; `only` zostawia wybrane wiersze. Oddaje nowe y.
pub fn wants(a: &mut App, u: &mut Ui, x: f32, y0: f32, wide: f32, only: &[&str]) -> f32 {
    let s = u.s;
    let Some(i) = a.order.filter(|_| a.lesson.is_none()) else { return y0 };
    let all = ALL[i].wants(&a.project, &a.sheet);
    let mut y = y0;
    for (n, q) in all.iter().filter(|q| only.is_empty() || only.contains(&q.name)).enumerate() {
        if n == 0 { u.text(x, y, "Wymagania zadania", 15.0, Bold, u.l.text); y += 23.0 * s }
        u.p.disc(x + 5.0 * s, y - 4.5 * s, 4.0 * s, if q.ok { GREEN } else { ACCENT });
        u.row(x + 19.0 * s, y, wide - 19.0 * s, q.name, &q.value, if q.ok { u.l.text } else { ACCENT });
        if u.hit([x, y - 15.0 * s, wide, 21.0 * s], q.name) {
            a.pick(Some(q.owner));
            // Zasieg i ladunek zmienia sie tylko w rakiecie, a o cenie decyduje okret.
            match q.name { "Zasięg" | "Ładunek" | "Wyrzut" | "Sprawne po rejsie" => a.go(Tab::Rocket), "Koszt" => a.go(Tab::Design), _ => {} }
        }
        y += 21.0 * s;
        if let Some(t) = ALL[i].tip(q, &a.project, &a.sheet) { y = u.p.wrap(x + 19.0 * s, y - 2.0 * s, wide - 19.0 * s, &t, 13.0 * s, u.l.sub) + 5.0 * s }
    }
    y
}

/// Cele w rogu widoku proby.
pub fn goals(v: &View, u: &mut Ui, f: R) {
    let Some(run) = &v.run else { return };
    let s = u.s;
    // Pod pierwszym niezrobionym celem jedno zdanie: jak idzie.
    let first = run.first();
    let now = first.map_or("", |i| run.goals[i].text());
    let high = if now.is_empty() { 71.0 } else { 92.0 } * s;
    let (x, y) = (f[0] + 10.0 * s, f[1] + f[3] - high - 10.0 * s);
    let wide = (f[2] - 86.0 * s).min(330.0 * s);
    let mut q = y + 18.0 * s;
    u.p.rect(x, y, wide, high, 7.0 * s, alpha(NIGHT.back, 0.62));
    let line = |u: &mut Ui, q: f32, text: &str, c: Col| {
        let px = (13.0 * s).min(13.0 * s * (wide - 34.0 * s) / u.p.width(text, 13.0 * s, Medium).max(1.0));
        u.p.text(x + 26.0 * s, q, text, px, Medium, c);
    };
    for (i, (g, t)) in run.goals.iter().zip(&run.order.goals).enumerate() {
        tick(u, x + 13.0 * s, q - 4.5 * s, 6.0 * s, g);
        line(u, q, t.text, if g.done() { GREEN } else { NIGHT.text });
        q += 21.0 * s;
        if first == Some(i) && !now.is_empty() { line(u, q, now, ACCENT); q += 21.0 * s }
    }
}

/// Wylacznik dzwieku; to samo robi klawisz M.
pub fn loud(a: &mut App, u: &mut Ui, r: R) { if u.button(r, if a.sound.on { "Wycisz" } else { "Włącz dźwięk" }, false) { a.sound.on = !a.sound.on } }

/// Co gracz wybral na karcie wyniku.
pub enum Choice { Close, Fix(Option<Owner>), Again, Next }

/// Karta z wynikiem proby na srodku widoku.
pub fn card(u: &mut Ui, v: &View, q: &Report, w: f32, h: f32) -> Option<Choice> {
    let s = u.s;
    let wide = (w - 24.0 * s).min(460.0 * s);
    let inner = wide - 40.0 * s;
    let won = v.run.as_ref().is_some_and(|r| r.medals(&v.t).passed);
    let good = won || matches!(q.cause, crate::model::report::Cause::Good);
    let title = if won { "Zadanie zaliczone" } else if good { "Udany strzał" } else if v.t.crushed.is_some() { "Okręt stracony" } else { "Tym razem się nie udało" };
    let verdict = v.run.as_ref().filter(|r| r.done()).map(|r| r.verdict(&v.t));
    let text = verdict.clone().unwrap_or(q.why.clone());
    let hint = if verdict.is_some() { String::new() } else { q.hint.clone() };
    let count = |u: &mut Ui, t: &str| if t.is_empty() { 0.0 } else { u.p.lines(t, 15.0 * s, inner) as f32 };
    let (n, k) = (count(u, &text), count(u, &hint));
    // Salwa miesci sie w jednym wierszu, a pod nim sa tylko rakiety, ktore zawiodly.
    let volley = q.shots.len() > 3;
    let flew = q.shots.iter().filter(|l| l.range.is_some()).count();
    let mut shots: Vec<(String, String)> = q.shots.iter().filter(|l| !volley || l.range.is_none() && l.fate.is_some()).take(3).map(|l| (format!("Rakieta {}", l.tube + 1), l.text.clone())).collect();
    if volley { shots.insert(0, ("Udane strzały".into(), format!("{flew} z {}", q.shots.len()))) }
    let high = (58.0 + 21.0 * (n + k) + if k > 0.0 { 8.0 } else { 0.0 } + if v.run.is_some() { 34.0 } else { 0.0 } + 22.0 * (2 + shots.len()) as f32 + 74.0) * s;
    let (x, y) = ((w - wide) / 2.0, ((h - high) / 2.0).max(60.0 * s));
    u.p.rect(x, y, wide, high, 12.0 * s, u.l.back);
    u.p.frame(x, y, wide, high, 12.0 * s, 2.0 * s, if good { GREEN } else { ACCENT });
    let tx = x + 20.0 * s;
    u.text(tx, y + 35.0 * s, title, 20.0, Bold, if good { GREEN } else { ACCENT });
    let mut c = u.p.wrap(tx, y + 62.0 * s, inner, &text, 15.0 * s, u.l.text);
    if k > 0.0 { c = u.p.wrap(tx, c + 8.0 * s, inner, &hint, 15.0 * s, ACCENT) }
    if let Some(r) = &v.run { medals(u, tx, c + 14.0 * s, r.medals(&v.t)); c += 34.0 * s }
    c += 8.0 * s;
    u.row(tx, c, inner, "Największa głębokość", &format!("{} m, {}% do zgniecenia", num(q.deepest, 0), num(100.0 * q.share, 0)), u.l.text);
    c += 22.0 * s;
    u.row(tx, c, inner, "Zużyte powietrze", &format!("{}% butli", num(100.0 * q.air / q.bottles.max(1.0), 0)), u.l.text);
    for (n, t) in &shots { c += 22.0 * s; u.row(tx, c, inner, n, t, u.l.text) }
    let (bw, by) = ((inner - 10.0 * s) / 2.0, y + high - 54.0 * s);
    let (l, r) = ([tx, by, bw, 40.0 * s], [tx + bw + 10.0 * s, by, bw, 40.0 * s]);
    if won {
        if u.button(l, "Płyń dalej", false) { return Some(Choice::Close) }
        if u.button(r, "Lista zadań", true) { return Some(Choice::Next) }
    } else if good {
        if u.button(l, "Od nowa", false) { return Some(Choice::Again) }
        if u.button(r, "Płyń dalej", true) { return Some(Choice::Close) }
    } else {
        if u.button(l, "Od nowa", false) { return Some(Choice::Again) }
        if u.button(r, "Popraw okręt", true) { return Some(Choice::Fix(q.owner)) }
        // Karta nie moze wiezic gracza: krzyzyk w rogu.
        let z = [x + wide - 42.0 * s, y + 8.0 * s, 34.0 * s, 34.0 * s];
        let m = [z[0] + z[2] / 2.0, z[1] + z[3] / 2.0];
        for d in [1.0, -1.0] { u.p.line([m[0] - 6.0 * s, m[1] - 6.0 * s * d], [m[0] + 6.0 * s, m[1] + 6.0 * s * d], 2.0 * s, u.l.sub) }
        if u.hit(z, "Zamknij") { return Some(Choice::Close) }
    }
    None
}
