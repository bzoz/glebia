//! Samouczki: krotkie zadania krok po kroku. Karta mowi, co zrobic, ramka pokazuje gdzie, a krok konczy sie sam,
//! gdy gracz to zrobi. Projekt gracza czeka z boku i wraca po ostatnim kroku.

use crate::app::{App, Tab};
use crate::model::{boat::Owner, order, shot::Wave, trial::*, *};
use crate::paint::{alpha, Weight::*};
use crate::ui::*;

pub struct Step {
    pub text: &'static str,
    /// Zakladka, na ktorej dzieje sie krok.
    pub tab: Tab,
    /// Poczatek nazwy przycisku do pokazania; liczy sie pierwszy, ktory jest na ekranie.
    pub show: &'static [&'static str],
    /// Kiedy krok jest zrobiony. Bez warunku gracz stuka „Dalej”.
    pub done: Option<fn(&App) -> bool>,
}
pub struct Lesson {
    /// Nazwa w zapisie: nie zmieniac.
    pub id: &'static str,
    pub name: &'static str,
    pub brief: &'static str,
    pub start: fn() -> Project,
    pub steps: &'static [Step],
}

/// Spokojne morze, na ktorym winda zawsze dziala.
pub const SEA: Sea = Sea { wave: Wave { height: 0.8, period: 6.0 }, bottom: 400.0 };

fn trial(a: &App, f: impl Fn(&Trial) -> bool) -> bool { a.trial.as_ref().is_some_and(|v| f(&v.t)) }
fn aimed(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && a.trial.as_ref().is_some_and(|v| (low..=high).contains(&v.aim_depth)) }
fn asked(a: &App, row: usize) -> bool { a.trial.as_ref().is_some_and(|v| v.asked == row) }
fn fired(a: &App) -> bool { trial(a, |t| t.tubes.iter().any(|q| *q != TubeState::Ready)) }
fn flew(a: &App) -> bool { trial(a, |t| t.events.iter().any(|e| matches!(e.1, Event::Ended(_, Fate::Flew)))) }
fn arrived(a: &App) -> bool { a.trial.as_ref().is_some_and(|v| v.aim_depth > 0.0 && v.there()) }
fn slow(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && trial(a, |t| (low - 0.1..=high + 0.1).contains(&(t.orders.speed / KNOT)) && (t.v - t.orders.speed).abs() < 0.5 * KNOT) }
/// Cala salwa jest juz w powietrzu.
fn empty(a: &App) -> bool { trial(a, |t| t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_)))) }

/// Okret z „Ciszy w ciesninie”, ale ze zwykla sruba: na 30 m kawituje od 10 wezlow.
fn loud() -> Project {
    let mut p = order::ALL.iter().find(|o| o.id == "cisza").unwrap().starter();
    p.boat.propeller = Propeller::Plain;
    let _ = p.balance();
    p
}
/// Okret z „Osmiu w rzedzie” ze zbyt krotkim odstepem salwy.
fn hasty() -> Project {
    let mut p = order::ALL.iter().find(|o| o.id == "osiem").unwrap().starter();
    p.salvo.gap = 5.0;
    p
}
fn level(a: &App) -> bool { (a.sheet.mass - a.sheet.lift).abs() < 2.0 && a.sheet.trim.to_degrees().abs() < 1.0 }

pub const ALL: [Lesson; 6] = [
    Lesson {
        id: "zanurzenie",
        name: "Zanurz się i wróć",
        brief: "Sterowanie w próbie: głębokość, przewijanie czasu, wskaźniki i start rakiety z windy.",
        start: Project::first,
        steps: &[
            Step { tab: Tab::Trial, show: &[], done: None, text: "To Twój okręt. Leży na wodzie, bo jego zbiorniki balastowe są pełne powietrza." },
            Step { tab: Tab::Trial, show: &["Głębokość"], done: Some(|a| aimed(a, 40.0, 100.0)), text: "Ustaw suwak Głębokość na około 60 m. Woda wejdzie do balastu i okręt zacznie schodzić." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu", "Głębokość"], done: Some(arrived), text: "Schodzenie trwa kilka minut. Popatrz chwilę, a potem stuknij Przewiń do celu." },
            Step { tab: Tab::Trial, show: &["Naprężenie kadłuba"], done: Some(|a| asked(a, 4)), text: "Im głębiej, tym mocniej woda ściska kadłub. Stuknij Naprężenie kadłuba, a gra pokaże rachunek." },
            Step { tab: Tab::Trial, show: &["Skąd ta liczba?"], done: None, text: "Przy 100% kadłub pęka. Tak samo możesz zapytać o każdą liczbę w tym panelu." },
            Step { tab: Tab::Trial, show: &["Wynurz się"], done: Some(|a| aimed(a, 0.0, 0.0)), text: "Czas wracać. Stuknij Wynurz się: sprężone powietrze wypchnie wodę z balastu." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu"], done: Some(|a| a.trial.as_ref().is_some_and(|v| v.aim_depth <= 0.0 && v.there())), text: "Przewiń do celu i poczekaj, aż okręt wypłynie." },
            Step { tab: Tab::Trial, show: &["Odpal"], done: Some(fired), text: "Ta rakieta startuje tylko z powierzchni. Stuknij Odpal 1, a winda wyniesie ją na pokład." },
            Step { tab: Tab::Trial, show: &["20×"], done: Some(flew), text: "Winda jedzie 4 minuty, więc czas płynie szybciej. Przy starcie gra sama zwolni." },
            Step { tab: Tab::Trial, show: &[], done: None, text: "Rakieta leci. Umiesz już zejść pod wodę, wrócić i strzelić." },
        ],
    },
    Lesson {
        id: "projekt",
        name: "Wzmocnij kadłub",
        brief: "Projektowanie: grubsze poszycie, równowaga ciężaru i wyporu, a potem sprawdzenie w morzu.",
        start: Project::first,
        steps: &[
            Step { tab: Tab::Design, show: &[], done: None, text: "To przekrój okrętu. Z lewej są jego części, z prawej ustawienia wybranej części i sprawdzenie projektu." },
            Step { tab: Tab::Design, show: &["Kadłub i kiosk"], done: Some(|a| a.design.chosen == Some(Owner::Hull)), text: "Ten kadłub cieknie na 146 m. Żeby go wzmocnić, wybierz Kadłub i kiosk." },
            Step { tab: Tab::Design, show: &["Grubość poszycia"], done: Some(|a| a.held.is_none() && a.project.boat.hull.plate >= 0.0215), text: "Zwiększ Grubość poszycia do 22 mm. Pasek wytrzymałości pokaże, ile teraz zniesie kadłub." },
            Step { tab: Tab::Design, show: &["Równoważ ołowiem"], done: Some(level), text: "Grubsza stal waży więcej i okręt by tonął. Stuknij Równoważ ołowiem: gra zdejmie nadmiar ołowiu z zęzy." },
            Step { tab: Tab::Design, show: &["Wypłyń na próbę"], done: Some(|a| a.tab == Tab::Trial), text: "Ciężar znów równa się wyporowi, więc okręt będzie wisiał w wodzie. Wypłyń na próbę." },
            Step { tab: Tab::Trial, show: &["Głębokość"], done: Some(|a| aimed(a, 145.0, 165.0)), text: "Ustaw głębokość na około 155 m. Stary kadłub już by tam ciekł." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu", "Głębokość"], done: Some(arrived), text: "Przewiń do celu. Gdy kadłub zatrzeszczy, przewijanie stanie: stuknij je wtedy jeszcze raz." },
            Step { tab: Tab::Trial, show: &["Naprężenie kadłuba"], done: None, text: "Trzeszczy, ale nie cieknie. Każdy milimetr stali to głębsze zanurzenie, ale też większy ciężar i cena." },
        ],
    },
    Lesson {
        id: "strzal",
        name: "Strzał spod wody",
        brief: "Wyrzut sprężonym powietrzem: głębokość pokrywy, zapas powietrza i zapłon nad falą.",
        start: Project::under,
        steps: &[
            Step { tab: Tab::Trial, show: &[], done: None, text: "Ten okręt strzela spod wody. Powietrze wypycha rakietę z rury, a silnik zapala się dopiero nad falą." },
            Step { tab: Tab::Trial, show: &["Pokrywa na 25 m"], done: Some(|a| aimed(a, 22.0, 45.0)), text: "O strzale decyduje głębokość pokrywy wyrzutni. Stuknij Pokrywa na 25 m." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu"], done: Some(arrived), text: "Przewiń do celu i poczekaj, aż okręt zawiśnie w wodzie." },
            Step { tab: Tab::Trial, show: &["Sprężone powietrze"], done: Some(|a| asked(a, 3)), text: "Każdy strzał zużywa powietrze z butli. Stuknij Sprężone powietrze i zobacz, na ile strzałów starczy." },
            Step { tab: Tab::Trial, show: &["Odpal"], done: Some(fired), text: "Okręt stoi, więc prąd wody nie przewróci rakiety. Stuknij Odpal. Gdy coś grozi, przycisk robi się pomarańczowy." },
            Step { tab: Tab::Trial, show: &[], done: Some(flew), text: "Najpierw otwiera się pokrywa. Potem powietrze wypycha rakietę, a nad wodą rusza silnik." },
            Step { tab: Tab::Trial, show: &[], done: None, text: "Udało się. Pusta rura napełniła się wodą i zbiornik kompensacyjny wyrównał ciężar. Czas na prawdziwe zadania." },
        ],
    },
    Lesson {
        id: "rakieta",
        name: "Rakieta na dwa człony",
        brief: "Zakładka Rakieta: zasięg, człony, długość i siła wyrzutu.",
        start: Project::under,
        steps: &[
            Step { tab: Tab::Rocket, show: &[], done: None, text: "To rakieta Twojego okrętu. Najważniejsza liczba jest po prawej: Zasięg, teraz 1374 km." },
            Step { tab: Tab::Rocket, show: &["2 człony"], done: Some(|a| a.project.rocket.stages.len() == 2), text: "Wybierz 2 człony i patrz na Zasięg. Pusty człon odpada, więc drugi silnik nie musi go już rozpędzać." },
            Step { tab: Tab::Rocket, show: &["Długość paliwa"], done: Some(|a| a.held.is_none() && (3.0..=4.5).contains(&a.project.rocket.stages[0].length)), text: "Rakieta urosła do 10,9 m i mocno wystaje z kadłuba. Skróć paliwo pierwszego członu do około 4 m." },
            Step { tab: Tab::Rocket, show: &["Nadciśnienie wyrzutu"], done: Some(|a| a.held.is_none() && a.project.tubes().is_some_and(|t| t.2.pressure > 775.0)), text: "Teraz wyrzut. Ustaw Nadciśnienie wyrzutu na co najmniej 0,8 MPa, a rakieta wyskoczy szybciej. Kosztuje to więcej powietrza." },
            Step { tab: Tab::Rocket, show: &[], done: None, text: "Zasięg nadal jest dużo większy niż na początku. Cięższa rakieta zmienia równowagę okrętu, więc po takich zmianach zajrzyj do zakładki Projekt." },
        ],
    },
    Lesson {
        id: "cisza",
        name: "Płyń po cichu",
        brief: "Hałas śruby: skąd się bierze i jak pomagają głębokość i wolniejszy rejs.",
        start: loud,
        steps: &[
            Step { tab: Tab::Trial, show: &["Głębokość"], done: Some(|a| aimed(a, 25.0, 38.0)), text: "Okręt podwodny broni się ciszą. Zejdź na około 30 m." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu", "Głębokość"], done: Some(arrived), text: "Przewiń do celu." },
            Step { tab: Tab::Trial, show: &["Prędkość"], done: Some(|a| slow(a, 11.0, 14.0)), text: "Ustaw Prędkość na 12 węzłów i poczekaj, aż okręt się rozpędzi. To trwa około minuty, więc możesz przyspieszyć czas." },
            Step { tab: Tab::Trial, show: &["Słychać z"], done: Some(|a| asked(a, 5)), text: "Słychać Cię teraz z ponad 7 km! Stuknij Słychać z, żeby zobaczyć, co tak hałasuje." },
            Step { tab: Tab::Trial, show: &["Skąd ta liczba?"], done: None, text: "To kawitacja: śruba kręci się tak szybko, że woda za nią wrze, a pękające bąble hałasują." },
            Step { tab: Tab::Trial, show: &["Głębokość"], done: Some(|a| aimed(a, 90.0, 125.0)), text: "Głębiej woda mocniej ściska bąble i nie daje im powstać. Zejdź na około 100 m." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu", "Głębokość"], done: Some(arrived), text: "Przewiń do celu i patrz na Słychać z." },
            Step { tab: Tab::Trial, show: &["Prędkość"], done: Some(|a| slow(a, 4.0, 8.0)), text: "Kawitacja ucichła, ale słychać jeszcze maszynownię i opływ kadłuba. Zwolnij do 8 węzłów." },
            Step { tab: Tab::Trial, show: &["Słychać z"], done: None, text: "Teraz słychać Cię z niecałych 500 m. Jeśli musisz płynąć szybko i płytko, wybierz w Projekcie cichą maszynownię i śrubę z siedmioma piórami." },
        ],
    },
    Lesson {
        id: "salwa",
        name: "Osiem strzałów z rzędu",
        brief: "Salwa: odstęp między strzałami i prędkość, które utrzymają okręt na głębokości.",
        start: hasty,
        steps: &[
            Step { tab: Tab::Trial, show: &["Pokrywa na 25 m"], done: Some(|a| aimed(a, 22.0, 45.0)), text: "Ten okręt ma osiem rakiet. Najpierw zejdź pod wodę: stuknij Pokrywa na 25 m." },
            Step { tab: Tab::Trial, show: &["Przewiń do celu"], done: Some(arrived), text: "Przewiń do celu." },
            Step { tab: Tab::Trial, show: &["Odstęp"], done: None, text: "Po strzale do rury wlewa się woda i okręt robi się cięższy. Pod suwakiem Odstęp gra liczy salwę naprzód: co 5 s okręt opadnie o prawie 60 m." },
            Step { tab: Tab::Trial, show: &["Odstęp"], done: Some(|a| a.held.is_none() && trial(a, |t| (30.0..=45.0).contains(&t.project.salvo.gap))), text: "Między strzałami pompy wyrzucają tę wodę za burtę. Daj im czas: ustaw Odstęp na 30 s." },
            Step { tab: Tab::Trial, show: &["Prędkość"], done: Some(|a| slow(a, 4.0, 8.0)), text: "Lepiej, ale nadal za głęboko. Ustaw Prędkość na 5 węzłów: gdy okręt płynie, stery pomagają trzymać głębokość." },
            Step { tab: Tab::Trial, show: &["Cała salwa"], done: Some(|a| trial(a, |t| !t.queue.is_empty()) || fired(a)), text: "Teraz okręt opadnie najwyżej o metr czy dwa. Stuknij Cała salwa." },
            Step { tab: Tab::Trial, show: &["20×"], done: Some(empty), text: "Salwa trwa prawie 4 minuty. Patrz, jak rury po kolei napełniają się wodą. Możesz przyspieszyć czas." },
            Step { tab: Tab::Trial, show: &[], done: None, text: "Osiem rakiet w powietrzu, a okręt został na miejscu. Umiesz już wszystko, czego trzeba do największych zadań." },
        ],
    },
];

/// Trwajacy samouczek i to, co gracz mial przed nim.
pub struct Run {
    pub which: usize,
    pub step: usize,
    /// Ile sekund krok jest juz zrobiony.
    ok: f32,
    /// Gdzie lezy karta: to, co pod nia, nie reaguje.
    pub card: R,
    back: Back,
}
struct Back { project: Project, order: Option<usize>, trial: Option<super::trial::View> }

pub fn start(a: &mut App, which: usize) {
    let l = &ALL[which];
    let back = Back { project: a.project.clone(), order: a.order.take(), trial: a.trial.take() };
    a.lend((l.start)());
    a.lesson = Some(Run { which, step: 0, ok: 0.0, card: [0.0; 4], back });
    a.go(l.steps[0].tab);
}
/// Konczy samouczek i oddaje graczowi jego okret.
pub fn stop(a: &mut App) {
    let Some(r) = a.lesson.take() else { return };
    a.lend(r.back.project);
    (a.order, a.trial) = (r.back.order, r.back.trial);
    a.tab = Tab::Orders;
}

/// Karta i ramka. Rysowane na koncu, gdy znane sa juz miejsca przyciskow.
pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32, dt: f32) {
    let Some(mut r) = a.lesson.take() else { return };
    r.card = [0.0; 4];
    // Karta z wynikiem strzalu ma pierwszenstwo.
    if a.tab == Tab::Trial && a.trial.as_ref().is_some_and(|v| v.card.is_some()) { a.lesson = Some(r); return }
    let s = u.s;
    let l = &ALL[r.which];
    let step = &l.steps[r.step];
    let last = r.step + 1 == l.steps.len();
    let away = a.tab != step.tab && !step.done.is_some_and(|f| f(a));
    // Zepsuta proba: bez okretu albo bez rakiet nie da sie zrobic nastepnego kroku.
    let spent = |t: &Trial| t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(e) if e != Fate::Flew));
    let broken = !away && !last && step.tab == Tab::Trial && trial(a, |t| t.crushed.is_some() || !t.flights.is_empty() && spent(t));
    // Nowa proba cofa samouczek do pierwszego kroku w morzu.
    let fresh = step.tab == Tab::Trial && trial(a, |t| t.time < 0.5 && t.events.is_empty() && t.flights.is_empty());
    let first = l.steps.iter().position(|q| q.tab == Tab::Trial && q.done.is_some()).unwrap_or(0);
    if fresh && r.step > first + 1 && !last { (r.step, r.ok) = (first, 0.0); a.lesson = Some(r); return }
    let done = !away && !broken && step.done.is_some_and(|f| f(a));
    r.ok = if done { r.ok + dt } else { 0.0 };

    let names = [(Tab::Orders, "Zadania"), (Tab::Design, "Projekt"), (Tab::Rocket, "Rakieta"), (Tab::Trial, "Próba")];
    let back = names.iter().find(|n| n.0 == step.tab).map_or("", |n| n.1);
    let text = if away { format!("Wróć do zakładki {back}, żeby dokończyć samouczek.") } else if broken { "Tym razem się nie udało. Stuknij Od nowa i spróbuj jeszcze raz.".into() } else { step.text.to_string() };
    let show: Vec<&str> = if away { vec![back] } else if broken { vec!["Od nowa"] } else { step.show.to_vec() };
    if !done { if let Some((m, room)) = show.iter().find_map(|n| u.marks.iter().zip(&u.rooms).find(|m| m.0.1.starts_with(n))).map(|(m, q)| (m.0, *q)) { point(u, m, room, a.time) } }

    let q = plan(w, h, s, if a.tab == Tab::Rocket { 300.0 } else { 225.0 });
    let f = if a.tab == Tab::Orders { [0.0, 54.0 * s, w, h - 54.0 * s] } else { q.field };
    let wide = (f[2] - if a.tab == Tab::Trial { 86.0 } else { 20.0 } * s).min(520.0 * s);
    let inner = wide - 32.0 * s;
    let px = 15.0 * s;
    let n = u.p.lines(&text, px, inner) as f32;
    let high = (32.0 + 20.0 * n + 50.0) * s;
    let x = f[0] + 10.0 * s;
    // W projekcie na dole lezy wykres rownowagi, wiec karta stoi u gory.
    let y = if a.tab == Tab::Design && !q.tall { f[1] + 10.0 * s } else { f[1] + f[3] - high - 10.0 * s };
    r.card = [x, y, wide, high];
    u.p.rect(x, y, wide, high, 10.0 * s, NIGHT.back);
    u.p.frame(x, y, wide, high, 10.0 * s, 2.0 * s, if done { GREEN } else { ACCENT });
    let tx = x + 16.0 * s;
    u.p.text(tx, y + 21.0 * s, &format!("{}, krok {} z {}", l.name, r.step + 1, l.steps.len()), 12.5 * s, Medium, NIGHT.sub);
    u.p.wrap(tx, y + 43.0 * s, inner, &text, px, NIGHT.text);
    let by = y + high - 41.0 * s;
    let look = std::mem::replace(&mut u.l, NIGHT);
    let quit = u.button([tx, by, 104.0 * s, 31.0 * s], if last { "Jeszcze raz" } else { "Zakończ" }, false);
    let next = [x + wide - 146.0 * s, by, 130.0 * s, 31.0 * s];
    let mut on = r.ok > 0.9;
    if done { u.p.center(next[0] + next[2] / 2.0, next[1] + 20.5 * s, "Dobrze!", 15.0 * s, Bold, GREEN) } else if step.done.is_none() && !away && !broken { on |= u.button(next, if last { "Gotowe" } else { "Dalej" }, true) }
    u.l = look;
    let which = r.which;
    if on && !last { r.step += 1; r.ok = 0.0 }
    a.lesson = Some(r);
    if quit { stop(a); if last { start(a, which) } } else if on && last { a.learn(which); stop(a) }
}

/// Pulsujaca ramka, a gdy przycisk jest poza widoczna czescia panelu, strzalka w jego strone.
fn point(u: &mut Ui, m: R, room: Option<R>, time: f32) {
    let s = u.s;
    let k = 0.5 + 0.5 * (time * 4.5).sin();
    let mid = m[1] + m[3] / 2.0;
    if let Some(q) = room.filter(|q| mid < q[1] || mid > q[1] + q[3]) {
        let down = mid > q[1];
        let (x, d) = (q[0] + q[2] / 2.0, if down { 1.0 } else { -1.0 });
        let y = if down { q[1] + q[3] - 30.0 * s } else { q[1] + 30.0 * s } + d * k * 6.0 * s;
        u.p.disc(x, y, 20.0 * s, alpha(NIGHT.back, 0.9));
        u.p.tri([x - 10.0 * s, y - 5.0 * s * d], [x + 10.0 * s, y - 5.0 * s * d], [x, y + 9.0 * s * d], 0.0, ACCENT);
        return;
    }
    // Uchwyt suwaka jest niski i szeroki: ramka obejmuje tez jego podpis.
    let m = if m[3] < 21.0 * s && m[2] > 100.0 * s { [m[0], m[1] - 21.0 * s, m[2], m[3] + 21.0 * s] } else { m };
    for (e, c) in [(4.0 + 4.0 * k, 0.35), (3.0, 1.0)] { let e = e * s; u.p.frame(m[0] - e, m[1] - e, m[2] + 2.0 * e, m[3] + 2.0 * e, 9.0 * s, 2.5 * s, alpha(ACCENT, c)) }
}
