//! Raport po probie: jedno zdanie o przyczynie, jedna wskazowka i liczby. Granice (predkosc, cisnienie, glebokosc)
//! szuka sie powtarzajac ten sam strzal w modelu (`Trial::again`), wiec zgadzaja sie z proba, a nie z tabela.

use super::{boat::{self, Owner}, order::*, trial::*, *};
use crate::ui::num;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Udany lot albo skok makiety.
    Good,
    /// Prad przewrocil rakiete, bo okret plynal za szybko.
    Speed,
    /// Okret byl przechylony.
    Tilt,
    /// Rakieta pekla w rurze.
    Broke,
    /// Za slaby wyrzut na te glebokosc.
    Weak,
    /// Silnik nie unosi rakiety.
    Engine,
    /// Zabraklo powietrza na wyrzut albo na szasowanie.
    NoAir,
    /// Winda pod woda.
    Drowned,
    Crushed,
    Leak,
    /// Okret opadl, bo byl za ciezki.
    Sunk,
    Bottom,
    /// Nic sie nie zepsulo, ale brakuje celu zamowienia.
    Goal,
    /// Nic sie nie wydarzylo.
    Quiet,
    /// Rakieta przepadla, a zadna pojedyncza zmiana jej nie ratuje.
    Mixed,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub tube: usize,
    /// Pusto, dopoki rakieta jest w drodze.
    pub fate: Option<Fate>,
    pub text: String,
    /// Zasieg [km], tylko po udanym locie.
    pub range: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub cause: Cause,
    pub why: String,
    /// Co zmienic; puste po udanej probie.
    pub hint: String,
    /// Element projektu do poprawienia, jezeli to projekt zawinil.
    pub owner: Option<Owner>,
    /// Najwieksza glebokosc [m] i jaka to czesc glebokosci zgniecenia. Po zgnieceniu licza sie z chwili zgniecenia.
    pub deepest: f64,
    pub share: f64,
    /// Najwiekszy przechyl w zanurzeniu [rad].
    pub pitch: f64,
    /// Powietrze wydane i pojemnosc butli [bar m3].
    pub air: f64,
    pub bottles: f64,
    pub shots: Vec<Line>,
}

struct Why { cause: Cause, why: String, hint: String, owner: Option<Owner> }
fn why(cause: Cause, owner: Option<Owner>, why: impl Into<String>, hint: impl Into<String>) -> Why { Why { cause, owner, why: why.into(), hint: hint.into() } }

/// Co zrobic, zeby okret trzymal glebokosc w czasie salwy: pompa, gdy nie nadaza, a poza tym stery.
fn hold(t: &Trial, v: f64) -> &'static str {
    let slow = boat::pump_need(t.sheet.after, t.project.salvo.gap) > t.sheet.comp.pump;
    if slow { "Wydłuż odstęp albo daj mocniejszą pompę kompensacji." } else if v < 1.9 { "Płyń 4 w. lub szybciej, wtedy pomagają stery." } else { "Płyń o 2 w. szybciej, wtedy pomagają stery." }
}
fn m(v: f64) -> String { format!("{} m", num(v, 0)) }
fn mpa(kpa: f64) -> String { format!("{} MPa", num(kpa / 1e3, 2)) }
fn down(v: f64, step: f64) -> f64 { (v / step + 1e-6).floor() * step }
fn up(v: f64, step: f64) -> f64 { (v / step - 1e-6).ceil() * step }

/// Granica miedzy `good`, gdzie `f` jest prawda, i `bad`, gdzie juz nie jest. Zwraca zawsze strone dobra.
fn edge(mut good: f64, mut bad: f64, f: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..9 { let c = (good + bad) / 2.0; if f(c) { good = c } else { bad = c } }
    good
}
fn device(t: &Trial, f: fn(&DeviceKind) -> bool) -> Option<Owner> { t.project.boat.bilge.iter().find(|q| f(&q.kind)).map(|q| Owner::Device(q.id)) }
fn section(t: &Trial, f: fn(&SectionKind) -> bool) -> Option<Owner> { t.project.boat.sections.iter().find(|s| f(&s.kind)).map(|s| Owner::Section(s.id)) }
fn tubes(t: &Trial) -> Option<Owner> { section(t, |k| matches!(k, SectionKind::Tubes { .. })) }
fn bottles(t: &Trial) -> Option<Owner> { device(t, |k| matches!(k, DeviceKind::Air { .. })) }
fn lead(t: &Trial) -> Option<Owner> { device(t, |k| matches!(k, DeviceKind::Lead { .. })) }
fn good(f: &Flight) -> bool { matches!(f.phase, Phase::Done(Fate::Flew | Fate::Splash)) }
/// Najmniejsza predkosc przy zaplonie, ktora radzi raport [m/s]. Ponizej niej ostrzega tez `Trial::warning`,
/// bo fala i drugi strzal salwy latwo zjadaja taki zapas.
const ALIVE: f64 = 5.0;
fn axis(t: &Trial, hatch: f64) -> f64 { hatch + t.sheet.outer / 2.0 + t.sheet.hump }
fn press(t: &mut Trial, kpa: f64) { if let Some((_, _, q)) = t.project.tubes_mut() { q.pressure = kpa } }
/// Najwieksze nadcisnienie, przy ktorym rakieta nie peka [kPa].
fn strongest(t: &Trial, f: &Flight) -> f64 {
    let safe = |p: f64| t.again(f, |t| press(t, p)).phase != Phase::Done(Fate::Broke);
    let mut top = 1000.0;
    while safe(top) && top < 1e6 { top *= 2.0 }
    edge(0.0, top, safe)
}
/// Poszycie, przy ktorym ta glebokosc jest `spare` razy plytsza od zgniecenia [mm].
fn plate(t: &Trial, depth: f64, spare: f64) -> String { num(up(t.project.boat.hull.plate * 1e3 * depth * spare / t.sheet.crush, 1.0), 0) }

impl Report {
    /// Wolac raz, po probie: szukanie granic powtarza strzal kilkadziesiat razy i moze zajac kilka ms.
    pub fn of(t: &Trial, run: Option<&Run>) -> Report {
        let deepest = deepest(t);
        let w = cause(t, run);
        Report {
            cause: w.cause, why: w.why, hint: w.hint, owner: w.owner,
            deepest,
            share: deepest / t.sheet.crush,
            pitch: t.lost.map_or(t.worst_pitch, |l| l.worst_pitch),
            air: t.used,
            bottles: t.sheet.air,
            shots: t.flights.iter().map(|f| line(t, f)).collect(),
        }
    }
    /// Przyczyna i wskazowka jednym ciagiem.
    pub fn text(&self) -> String { if self.hint.is_empty() { self.why.clone() } else { format!("{} {}", self.why, self.hint) } }
}

fn line(t: &Trial, f: &Flight) -> Line {
    let fate = if let Phase::Done(e) = f.phase { Some(e) } else { None };
    let range = (fate == Some(Fate::Flew)).then_some(t.sheet.rocket.range);
    let text = match fate {
        None => "w drodze".into(),
        Some(Fate::Flew) => format!("poleciała na {} km", num(t.sheet.rocket.range, 0)),
        Some(Fate::Splash) => format!("wyskoczyła na {} m", num(hop(t, f).max(0.0), 1)),
        Some(Fate::Toppled) => "przewróciła się".into(),
        Some(Fate::Broke) => "pękła w rurze".into(),
        Some(Fate::Sank) => "nie wyszła z wody".into(),
        Some(Fate::Ice) => "rozbiła się o lód".into(),
    };
    Line { tube: f.tube, fate, text, range }
}

fn cause(t: &Trial, run: Option<&Run>) -> Why {
    if let Some(l) = t.lost { return crushed(t, &l) }
    let done = run.is_some_and(Run::done);
    if !done {
        if let Some(f) = t.flights.iter().rev().find(|f| matches!(f.phase, Phase::Done(_)) && !good(f)) { return shot(t, f) }
        if let Some(w) = stuck(t) { return w }
        if t.events.iter().any(|e| matches!(e.1, Event::Leak(_))) {
            let d = deepest(t);
            return why(Cause::Leak, Some(Owner::Hull), format!("Kadłub zaczął przeciekać, bo okręt zszedł na {}.", m(d)),
                format!("Poszycie {} mm nie cieknie do {}. Na tę głębokość daj {} mm.", num(t.project.boat.hull.plate * 1e3, 0), m(down(LEAK * t.sheet.crush, 1.0)), plate(t, d, 1.0 / LEAK)));
        }
        if let Some((r, i)) = run.and_then(|r| r.goals.iter().position(|g| !g.done()).map(|i| (r, i))) { return lack(t, r.order.goals[i].need) }
    }
    let n = t.flights.iter().filter(|f| flew(f)).count();
    let far = num(t.sheet.rocket.range, 0);
    if n == 1 { return why(Cause::Good, None, format!("Rakieta poleciała na {far} km."), "") }
    if n > 1 { return why(Cause::Good, None, format!("Udane strzały: {n}, każdy na {far} km."), "") }
    let best = t.flights.iter().filter(|f| good(f)).map(|f| hop(t, f)).fold(f64::NEG_INFINITY, f64::max);
    if best.is_finite() { return why(Cause::Good, None, format!("Makieta wyskoczyła na {} m nad wodę.", num(best.max(0.0), 1)), "") }
    if t.seen(Event::Dived) { return why(Cause::Quiet, None, format!("Okręt zszedł na {} i nie strzelał.", m(deepest(t))), "") }
    why(Cause::Quiet, None, "Okręt nie zanurzył się i nie strzelał.", "")
}

fn crushed(t: &Trial, l: &Lost) -> Why {
    let mm = num(t.project.boat.hull.plate * 1e3, 0);
    // Gracz kazal zejsc tak gleboko albo tam, gdzie kadlub juz cieknie.
    if t.aimed >= LEAK * t.sheet.crush {
        return why(Cause::Crushed, Some(Owner::Hull), format!("Kadłub zgniotło na {}, bo poszycie {mm} mm więcej nie wytrzyma.", m(l.depth)),
            format!("Nie schodź poniżej {} albo na {} daj {} mm.", m(down(t.sheet.test, 1.0)), m(t.aimed), plate(t, t.aimed, t.sheet.crush / t.sheet.test)));
    }
    // Awaria zaczela to, czego gracz nie zatrzymal.
    if let Some(q) = t.events.iter().rev().find_map(|e| match e.1 { Event::Trouble(Trouble::Lid(_)) => None, Event::Trouble(q) => Some(q), _ => None }) {
        return match q {
            Trouble::Breach(_) => why(Cause::Sunk, device(t, |k| matches!(k, DeviceKind::Compensation { .. })), format!("Przeciek obciążył okręt i ściągnął go na {}, gdzie zgniotło kadłub.", m(l.depth)), "Im płycej, tym wolniej wpada woda. Wynurzaj się od razu albo daj większy zbiornik i mocniejszą pompę."),
            Trouble::Planes | Trouble::Lid(_) => why(Cause::Sunk, None, format!("Zacięte stery ściągnęły okręt na {}, gdzie zgniotło kadłub.", m(l.depth)), "Stery działają tym mocniej, im szybciej płynie okręt. Zwolnij albo szasuj balast."),
        };
    }
    let heavy = num(l.heavy.max(0.0), 0);
    let text = format!("Okręt był za ciężki o {heavy} t i opadł na {}, gdzie zgniotło kadłub.", m(l.depth));
    if t.sheet.mass - t.sheet.lift > t.sheet.comp.water { return why(Cause::Sunk, lead(t), text, "Zdejmij coś ciężkiego i zrównoważ okręt ołowiem.") }
    if t.flights.is_empty() { return why(Cause::Sunk, lead(t), text, "Zrównoważ okręt albo zejdź płycej i płyń szybciej, wtedy trzymają go stery.") }
    let filled: f64 = t.flights.len() as f64 * t.sheet.after;
    let most = t.sheet.comp.water;
    let hint = if filled > most { format!("Po strzałach przybyło {} t wody, a zbiornik odda najwyżej {} t. Powiększ go.", num(filled, 0), num(most, 0)) }
        else { format!("Po każdym strzale przybywa {} t wody, a pompa wyrzuca ją przez {} s. Daj mocniejszą albo dłuższy odstęp.", num(t.sheet.after, 1), num(up(t.sheet.after / t.sheet.comp.pump.max(1e-3), 1.0), 0)) };
    why(Cause::Sunk, device(t, |k| matches!(k, DeviceKind::Compensation { .. })), text, hint)
}

/// Okret nie wraca: puste butle albo dno.
fn stuck(t: &Trial) -> Option<Why> {
    if t.surfaced() { return None }
    let most = t.sheet.air;
    if t.orders.blow && t.air < 0.01 * most.max(1.0) {
        let need = t.sheet.ballast * pressure(t.depth) / 100.0;
        let hint = if need > most { format!("Na tej głębokości balast opróżni dopiero {} m³ butli, a okręt ma {}.", num(up(need / 250.0, 1.0), 0), num(most / 250.0, 0)) } else { "Szasuj wcześniej, zanim powietrze pójdzie na strzały.".into() };
        return Some(why(Cause::NoAir, bottles(t), format!("Butle są puste, a okręt wciąż jest na {}.", m(t.depth)), hint));
    }
    if t.seen(Event::Bottom) && t.depth + t.sheet.outer / 2.0 >= t.sea.bottom - 0.5 {
        let own = axis(t, 0.0) - t.sheet.hump;
        let text = format!("Okręt leży na dnie, na {}.", m(t.sea.bottom));
        if t.aimed + own > t.sea.bottom { return Some(why(Cause::Bottom, None, text, format!("Zadana głębokość to {}. Ustaw mniejszą.", m(t.aimed)))) }
        return Some(why(Cause::Bottom, lead(t), text, "Był za ciężki. Zrównoważ okręt ołowiem."));
    }
    None
}

/// Dlaczego strzal sie nie udal: przyczyna jest pierwsza zmiana, po ktorej ten sam strzal wychodzi.
fn shot(t: &Trial, f: &Flight) -> Why {
    let spec = t.project.tubes().map(|q| q.2.clone()).unwrap_or(Tube { launch: Launch::Air, wet: false, pressure: 0.0 });
    let ok = |change: &dyn Fn(&mut Trial)| good(&t.again(f, change));
    let deep = m(f.hatch.max(0.0));
    if f.phase == Phase::Done(Fate::Ice) { return why(Cause::Drowned, None, "Rakieta rozbiła się o lód.", "Najpierw przebij lód kioskiem i wynurz się.") }
    let sank = f.phase == Phase::Done(Fate::Sank);
    if f.phase == Phase::Done(Fate::Broke) {
        let g = t.sheet.slug.push(f.over) / G;
        return why(Cause::Broke, tubes(t), format!("Rakieta pękła w rurze, bo wyrzut pchnął ją z siłą {} razy większą od jej ciężaru.", num(g, 0)),
            format!("Zmniejsz nadciśnienie z {} do {}.", mpa(f.over), mpa(down(strongest(t, f), 10.0))));
    }
    if spec.launch == Launch::Lift {
        if sank { return why(Cause::Drowned, None, format!("Winda działa tylko na powierzchni, a pokrywa była na {deep}."), "Wynurz się przed strzałem.") }
    } else if f.over < 0.99 * spec.pressure && ok(&|t| press(t, spec.pressure)) {
        // Wskaznik pokazuje cisnienie w butlach, wiec i tutaj licza sie bary.
        let most = t.sheet.air;
        if most <= 0.0 { return why(Cause::NoAir, None, "Rakieta została w rurze, bo okręt nie ma butli z powietrzem.", "Wstaw butle w zęzie.") }
        let bore = std::f64::consts::PI * t.sheet.tube[0].powi(2) / 4.0 * t.sheet.tube[1];
        let takes = |q: &Flight| (pressure(q.hatch) + spec.pressure) / 100.0 * bore;
        let need = takes(f);
        let text = format!("W butlach zostało {} bar, a strzał z {deep} bierze {}.", num(250.0 * f.air / most, 0), num(up(250.0 * need / most, 1.0), 0));
        let shots: f64 = t.flights.iter().map(|q| takes(q).min(q.air)).sum();
        let hint = if need > most { format!("Na jeden strzał trzeba {} m³ butli, a okręt ma {}.", num(up(need / 250.0, 1.0), 0), num(most / 250.0, 0)) }
            else if t.used > 2.0 * shots { "Powietrze poszło na szasowanie. Naładuj butle na powierzchni albo je powiększ.".into() }
            else { "Powiększ butle albo naładuj je na powierzchni przed następnym strzałem.".into() };
        return why(Cause::NoAir, bottles(t), text, hint);
    }
    let level = |t: &mut Trial| t.pitch = -t.sway();
    if !sank {
        let at = |v: f64| ok(&|t| t.v = v);
        if spec.launch != Launch::Lift && f.speed > 0.1 * KNOT && at(0.0) {
            let most = edge(0.0, f.speed, at) / KNOT;
            let most = if most >= 2.0 { num(down(most, 1.0), 0) } else { num(down(most, 0.1), 1) };
            return why(Cause::Speed, None, format!("Rakieta przewróciła się, bo okręt płynął {} w.", num(f.speed / KNOT, if f.speed < 10.0 * KNOT { 1 } else { 0 })), format!("Przy {deep} da się strzelać do ok. {most} w."));
        }
        if ok(&level) {
            let most = edge(0.0, f.angle, |a| ok(&|t| t.pitch = a - t.sway()));
            // Fala buja nawet dobrze wywazonym okretem.
            let sway = t.swell().tilt(t.sheet.length, (f.hatch + t.sheet.hump).max(0.0)).abs();
            let hint = format!("Rakieta wytrzyma ok. {}°. ", num(down(most.abs().to_degrees(), 0.1), 1)) + if sway > most.abs() { "Tak buja fala: wydłuż okręt albo poczekaj na spokojną chwilę." } else { "Zrównoważ okręt i poczekaj, aż wyrówna trym." };
            return why(Cause::Tilt, if sway > most.abs() { Some(Owner::Hull) } else { lead(t) }, format!("Rakieta przewróciła się, bo okręt był przechylony o {}°.", num(f.angle.abs().to_degrees(), 1)), hint);
        }
    }
    if spec.launch != Launch::Lift {
        // Ile trzeba docisnac albo jak plytko podejsc, z zapasem predkosci.
        let ok = |change: &dyn Fn(&mut Trial)| { let q = t.again(f, change); good(&q) && (t.dummy || q.ignition >= ALIVE) };
        let most = strongest(t, f);
        let more = (most > f.over && ok(&|t| press(t, most))).then(|| up(edge(most, f.over, |p| ok(&|t| press(t, p))), 10.0));
        let at = |h: f64| ok(&|t| t.depth = axis(t, h));
        let less = (f.hatch > 1.0 && at(0.5)).then(|| down(edge(0.5, f.hatch, at), 1.0)).filter(|h| *h >= 1.0);
        // Wczesniejsze strzaly z tej samej salwy wyszly, a ten nie, bo okret opadl: winna jest glebokosc, nie wyrzut.
        if let Some(q) = t.flights.iter().find(|q| q.time < f.time && f.time - q.time < 900.0 && good(q) && f.hatch - q.hatch > 3.0 && (f.hatch - q.hatch > 20.0 || at(q.hatch))) {
            return why(Cause::Weak, device(t, |k| matches!(k, DeviceKind::Compensation { .. })), format!("W czasie salwy okręt opadł o {}, a z {deep} rakieta nie daje rady wylecieć.", m(f.hatch - q.hatch)),
                hold(t, f.speed));
        }
        let hint = match (more, less) {
            (Some(p), Some(h)) => format!("Podnieś nadciśnienie do {} albo podejdź na {}.", mpa(p), m(h)),
            (Some(p), None) => format!("Podnieś nadciśnienie do {}.", mpa(p)),
            (None, Some(h)) => format!("Podejdź na {}.", m(h)),
            _ => String::new(),
        };
        if !hint.is_empty() {
            let text = if sank { format!("Rakieta nie wyszła z wody, bo {} to za mało na wyrzut z {deep}.", mpa(f.over)) } else { format!("Rakieta spadła, bo przy zapłonie leciała tylko {} m/s.", num(f.ignition, 0)) };
            return why(Cause::Weak, tubes(t), text, hint);
        }
    }
    if let (false, Some(s)) = (sank, t.project.rocket.stages.first()) {
        let burn = |b: f64| ok(&|t: &mut Trial| { t.project.rocket.stages[0].burn = b; t.sheet = t.project.sheet() });
        let text = format!("Silnik pcha rakietę z siłą tylko {} jej ciężaru.", num(t.sheet.rocket.lift, 1));
        if burn(s.burn / 5.0) { return why(Cause::Engine, tubes(t), text, format!("Skróć czas palenia z {} do {} s.", num(s.burn, 0), num(down(edge(s.burn / 5.0, s.burn, burn), 1.0), 0))) }
    }
    if sank { return why(Cause::Mixed, tubes(t), format!("Rakieta nie wyszła z wody z {deep}."), "Zmniejsz jej masę albo podejdź płycej.") }
    why(Cause::Mixed, None, format!("Rakieta przewróciła się: okręt płynął {} w. z przechyłem {}°.", num(f.speed / KNOT, 1), num(f.angle.abs().to_degrees(), 1)), "Zwolnij i wyrównaj okręt przed strzałem.")
}

/// Nic sie nie zepsulo, ale cel nie jest zrobiony.
fn lack(t: &Trial, need: Need) -> Why {
    let w = |owner, a: String, b: String| why(Cause::Goal, owner, a, b);
    let far = t.sheet.rocket.range;
    let short = |km: f64| w(tubes(t), format!("Rakieta ma zasięg {} km, a trzeba {}.", num(far, 0), num(km, 0)), "Dodaj paliwa albo zmniejsz ładunek.".into());
    let shallow = |hatch: f64| t.flights.iter().rev().find(|f| !from(f, hatch)).map(|f| w(None, if f.hatch > 0.0 { format!("Przy strzale pokrywa była na {}, a ma być na {}.", m(f.hatch), num(hatch, 0)) } else { format!("Rakieta wystartowała z powierzchni, a pokrywa ma być na {}.", m(hatch)) }, "Zanurz się głębiej i strzel jeszcze raz.".into()));
    let none = || w(None, "W tej próbie nie było jeszcze strzału.".into(), String::new());
    match need {
        Need::Deep(d) | Need::Dry(d) => {
            if !t.seen(Event::Dived) && t.surfaced() { return w(None, format!("Okręt się nie zanurzył, a trzeba zejść na {}.", m(d)), "Ustaw głębokość.".into()) }
            let owner = (d > t.sheet.test).then_some(Owner::Hull);
            w(owner, format!("Okręt zszedł na {}, a trzeba na {}.", m(deepest(t).max(0.0)), num(d, 0)), if owner.is_some() { format!("Z zapasem wytrzyma {}. Daj {} mm poszycia.", m(t.sheet.test), plate(t, d, t.sheet.crush / t.sheet.test)) } else { "Ustaw większą głębokość.".into() })
        }
        Need::Back(_) => w(None, format!("Okręt nie wrócił na powierzchnię, jest na {}.", m(t.depth.max(0.0))), "Wynurz się i poczekaj, aż balast będzie pusty.".into()),
        Need::Lift(km) => {
            if t.project.tubes().is_none_or(|q| q.2.launch != Launch::Lift) { return w(tubes(t), "Rakieta ma wystartować z windy, a okręt jej nie ma.".into(), "Zmień rodzaj wyrzutni na windę.".into()) }
            if far < km { short(km) } else { none() }
        }
        Need::Hops { count, hatch, height } | Need::Even { count, hatch, low: height, .. } => {
            let Some(f) = t.flights.last() else { return none() };
            if let Some(w) = shallow(hatch) { return w }
            if hop(t, f) >= height { return w(None, format!("Udane skoki: {} z {count}.", t.flights.iter().filter(|f| hop(t, f) >= height).count()), "Załaduj makietę i strzel jeszcze raz.".into()) }
            let most = strongest(t, f);
            let high = |p: f64| hop(t, &t.again(f, |t| press(t, p))) >= height;
            w(tubes(t), format!("Makieta wyskoczyła na {} m, a trzeba na {}.", num(hop(t, f).max(0.0), 1), num(height, 0)), if high(most) { format!("Podnieś nadciśnienie do {}.", mpa(up(edge(most, f.over, high), 10.0))) } else { "Zmniejsz masę rakiety.".into() })
        }
        Need::Exit { hatch } => shallow(hatch).unwrap_or_else(none),
        Need::Range { hatch, km } => if far < km { short(km) } else { shallow(hatch).unwrap_or_else(none) },
        Need::Pair { hatch, within } => {
            if t.tubes.len() < 2 { return w(tubes(t), "Okręt ma jedną wyrzutnię, a trzeba dwóch strzałów.".into(), "Dodaj drugą kolumnę wyrzutni.".into()) }
            let good: Vec<f64> = t.flights.iter().filter(|f| flew(f) && from(f, hatch)).map(|f| f.time).collect();
            if let [.., a, b] = good[..] { return w(None, format!("Drugi strzał padł po {} s, a trzeba najwyżej {}.", num(b - a, 0), num(within, 0)), "Odpal obie rakiety salwą.".into()) }
            shallow(hatch).unwrap_or_else(|| w(None, format!("Udany był {} z 2 strzałów.", good.len()), "Odpal obie rakiety salwą.".into()))
        }
        Need::Proof { depth, knots } => {
            if t.seen(Event::Creak) { return w(Some(Owner::Hull), format!("Kadłub zaczął trzeszczeć na {}, a ma być cicho do {}.", m(CREAK * t.sheet.crush), num(depth, 0)), format!("Daj {} mm poszycia.", plate(t, depth, 1.0 / CREAK))) }
            if deepest(t) < depth - SLACK { return w(None, format!("Okręt zszedł na {}, a trzeba na {}.", m(deepest(t).max(0.0)), num(depth, 0)), "Ustaw większą głębokość.".into()) }
            let most = t.sheet.speed / KNOT;
            if most < knots - 0.5 { return w(section(t, |k| matches!(k, SectionKind::Reactor { .. })), format!("Okręt płynie najwyżej {} w., a trzeba {}.", num(most, 0), num(knots, 0)), "Daj mocniejszy reaktor.".into()) }
            w(None, format!("Na {} okręt płynął za wolno, a trzeba {} w.", m(depth), num(knots, 0)), "Zejdź na tę głębokość z pełną prędkością.".into())
        }
        Need::Deck { count, km, payload, within } => {
            if t.project.tubes().is_none_or(|q| q.2.launch != Launch::Lift) { return w(tubes(t), "Rakiety mają startować z windy, a okręt jej nie ma.".into(), "Zmień rodzaj wyrzutni na windę.".into()) }
            if t.tubes.len() < count { return w(tubes(t), format!("Okręt ma za mało wyrzutni: {} z {count}.", t.tubes.len()), "Dodaj kolumny wyrzutni.".into()) }
            if t.project.rocket.payload < payload { return w(tubes(t), format!("Rakieta niesie {} kg, a trzeba {}.", num(t.project.rocket.payload, 0), num(payload, 0)), "Zwiększ ładunek i sprawdź zasięg.".into()) }
            if far < km { return short(km) }
            let good = deck(t);
            if good.len() < count {
                if t.flights.len() > good.len() { return w(None, format!("Po wynurzeniu ruszyło {} z {count} rakiet.", good.len()), "Winda musi ruszyć dopiero na powierzchni.".into()) }
                return if t.flights.is_empty() { none() } else { w(None, format!("Wystartowały {} z {count} rakiet.", good.len()), "Odpal następne.".into()) };
            }
            w(None, format!("Ostatnia rakieta wystartowała {} min po wynurzeniu, a trzeba w {}.", num(good[count - 1].1 / 60.0, 1), num(within / 60.0, 0)), "Odpal całą salwę zaraz po wynurzeniu.".into())
        }
        Need::Volley { count, hatch, drift, km, within } => {
            if t.tubes.len() < count { return w(tubes(t), format!("Okręt ma za mało wyrzutni: {} z {count}.", t.tubes.len()), "Dodaj kolumny albo drugi rząd.".into()) }
            if far < km { return short(km) }
            let good: Vec<&Flight> = t.flights.iter().filter(|f| flew(f) && from(f, hatch - drift)).collect();
            if t.flights.is_empty() { return none() }
            if good.iter().filter(|f| t.full(f.wave)).count() < count && t.flights.iter().any(|f| !t.full(f.wave)) { return w(None, "Przy lodzie fala jest za mała, więc te strzały się nie liczą.".into(), "Odpłyń co najmniej pół kilometra od lodu i dopiero strzelaj.".into()) }
            if good.len() < count { return shallow(hatch - drift).unwrap_or_else(|| w(None, format!("Poleciało {} z {count} rakiet.", good.len()), "Odpal wszystkie jedną salwą.".into())) }
            let took = good[good.len() - 1].time - good[good.len() - count].time;
            if took > within { return w(None, format!("Salwa trwała {} s, a trzeba zmieścić się w {}.", num(took, 0), num(within, 0)), format!("Ustaw odstęp najwyżej {} s.", num(down(within / (count - 1) as f64, 5.0), 0))) }
            shallow(hatch).unwrap_or_else(none)
        }
        Need::Steady { count, pitch, drift, within } => {
            let q = &t.swing;
            let (deg, off) = (q.pitch.to_degrees(), q.drift());
            if q.shots == 0 { return none() }
            if deg > pitch { return w(None, format!("W czasie salwy okręt pochylił się o {}°, a wolno o {}°.", num(deg, 1), num(pitch, if pitch < 1.0 { 1 } else { 0 })), "Zmień kolejność strzałów albo wydłuż odstęp.".into()) }
            if off > drift {
                let comp = device(t, |k| matches!(k, DeviceKind::Compensation { .. }));
                return w(comp, format!("W czasie salwy głębokość zmieniła się o {} m, a wolno o {}.", num(up(off, 0.1), 1), num(drift, 0)), hold(t, t.v).into());
            }
            if q.last - q.first > within { return w(None, format!("Salwa trwała {} s, a trzeba zmieścić się w {}.", num(q.last - q.first, 0), num(within, 0)), "Ustaw krótszy odstęp.".into()) }
            w(None, format!("Salwa miała {} z {count} strzałów.", q.shots.min(count)), if q.shots < count { "Odpal wszystkie rakiety jedną salwą.".into() } else { format!("Poczekaj {} s, aż okręt się uspokoi.", num(SETTLE, 0)) })
        }
        Need::Voyage { days } => w(None, format!("Rejs trwał {} dni, a ma trwać {}.", num(t.days, 0), num(days, 0)), "Zanurz się i wybierz rejs.".into()),
        Need::Aged { count, days, hatch, km } => {
            if t.tubes.len() < count { return w(tubes(t), format!("Okręt ma za mało wyrzutni: {} z {count}.", t.tubes.len()), "Dodaj kolumny albo drugi rząd.".into()) }
            if far < km { return short(km) }
            if t.days < days { return w(None, format!("Rakiety mają lecieć po {} dniach rejsu, a minęło {}.", num(days, 0), num(t.days, 0)), "Najpierw rejs, potem strzały.".into()) }
            let live = t.project.rocket.ready(t.tubes.len() as u32, days) as usize;
            if live < count {
                // Psuje sie najmniej trwale paliwo.
                let weak = t.project.rocket.stages.iter().map(|s| s.fuel).min_by(|a, b| a.data().life.total_cmp(&b.data().life)).map_or("", Fuel::name);
                return w(tubes(t), format!("Po {} dniach działa {live} z {} rakiet, a trzeba {count}.", num(days, 0), t.tubes.len()), format!("Paliwo {weak} za szybko się psuje. Weź trwalsze albo dodaj wyrzutnie."));
            }
            if t.flights.iter().any(|f| f.days < days) { return w(None, "Część rakiet poleciała przed rejsem.".into(), "Najpierw rejs, potem strzały.".into()) }
            let good = t.flights.iter().filter(|f| flew(f) && from(f, hatch)).count();
            shallow(hatch).unwrap_or_else(|| if t.flights.is_empty() { none() } else { w(None, format!("Poleciało {good} z {count} rakiet."), "Odpal następne.".into()) })
        }
        Need::Crack { soft } => {
            if t.seen(Event::Bent) { return w(Some(Owner::Hull), "Lód zgniótł zwykły kiosk.".into(), "W projekcie kadłuba wybierz kiosk do lodu.".into()) }
            if soft && t.blew { return w(None, "Lód pękł dopiero po szasowaniu.".into(), "Powiększ zbiornik kompensacyjny.".into()) }
            if t.seen(Event::Stuck) { return w(None, format!("Wypór pchał lód z siłą {} t, a trzeba {}.", num(t.push.max(0.0), 0), num(t.hard(), 0)), "Szasuj balast albo daj większy zbiornik kompensacyjny.".into()) }
            if t.x < t.sea.strip[0] { return w(None, format!("Do lodu zostało {} km.", num((t.sea.strip[0] - t.x) / 1e3, 1)), "Płyń dalej pod wodą, a wynurz się dopiero pod lodem.".into()) }
            if t.x > t.sea.strip[1] { return w(None, "Okręt przepłynął pod lodem i go nie przebił.".into(), "Zacznij od nowa i zatrzymaj się, zanim lód się skończy.".into()) }
            w(None, "Okręt nie dotknął jeszcze lodu.".into(), "Wynurz się.".into())
        }
        Need::Hole { count, km, within } => {
            if t.tubes.len() < count { return w(tubes(t), format!("Okręt ma za mało wyrzutni: {} z {count}.", t.tubes.len()), "Dodaj kolumny albo drugi rząd.".into()) }
            if far < km { return short(km) }
            if t.flights.is_empty() { return none() }
            let good: Vec<&Flight> = t.flights.iter().filter(|f| flew(f)).collect();
            if good.len() >= count {
                let took = good[good.len() - 1].time - good[good.len() - count].time;
                return w(None, format!("Salwa trwała {} s, a trzeba zmieścić się w {}.", num(took, 0), num(within, 0)), if t.project.tubes().is_some_and(|q| q.2.launch == Launch::Lift) { "Winda wynosi je po jednej. Weź wyrzut powietrzem albo gazem." } else { "Odpal wszystkie jedną salwą." }.into())
            }
            w(None, format!("Z przerębla poleciało {} z {count} rakiet.", good.len()), "Stój w przeręblu i odpal całą salwę.".into())
        }
        Need::Under { depth, .. } => w(None, format!("Okręt nie wrócił pod lód na {}.", m(depth)), "Zanurz się po salwie.".into()),
        Need::Passage { km, within, heard } => {
            let way = passage(t, km, heard);
            let pace = km * 1e3 / within;
            let speed = num(up(pace / KNOT, 0.1), 1);
            if t.trail.len() < 2 { return w(None, "Okręt nie wypłynął jeszcze w cieśninę.".into(), format!("Płyń co najmniej {speed} w.")) }
            // Co slychac najdalej przy potrzebnej predkosci na najwiekszej glebokosci, na ktorej okret byl.
            let depth = if t.surfaced() { deepest(t) } else { t.depth };
            let parts = t.sheet.noise(&t.project, pace, depth);
            let far = boat::heard(boat::total(&parts));
            if way.now > heard && far > heard {
                let loud = (0..4).max_by(|a, b| parts[*a].1.total_cmp(&parts[*b].1)).unwrap_or(0);
                let (owner, hint) = match loud {
                    0 => (section(t, |k| matches!(k, SectionKind::Reactor { .. })), "Najgłośniejsze są pompy reaktora. Weź cichszy reaktor."),
                    1 => (section(t, |k| matches!(k, SectionKind::Engine { .. })), "Najgłośniejsza jest maszynownia. Weź cichszą."),
                    2 => (Some(Owner::Hull), "Najgłośniej szumi woda na kadłubie. Zmniejsz go albo usuń garb."),
                    _ => (None, "Najgłośniejsza jest śruba. Zejdź głębiej, wtedy przestanie się pienić."),
                };
                return w(owner, format!("Przy {speed} w. okręt słychać z {}, a wolno z {}.", m(far), num(heard, 0)), hint.into());
            }
            if way.now > heard { return w(None, format!("Okręt płynął {} w. i było go słychać z {}.", num(t.v / KNOT, 1), m(way.now)), format!("Płyń ok. {speed} w.")) }
            if way.last.is_finite() { return w(None, format!("Ostatnie {} km zajęło {} min, a trzeba w {}.", num(km, 0), num((way.last / 60.0).ceil(), 0), num(within / 60.0, 0)), format!("Płyń co najmniej {speed} w.")) }
            w(None, format!("Okręt przepłynął cicho {} km z {}.", num(way.run, 1), num(km, 0)), format!("Płyń dalej, co najmniej {speed} w."))
        }
    }
}
