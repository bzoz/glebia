//! Samouczki: krotkie zadania krok po kroku. Karta mowi, co zrobic i po co, ramka pokazuje gdzie, a krok konczy sie sam,
//! gdy gracz to zrobi. Nastepna karta zaczyna sie od skutku, z liczba wzieta z gry.
//! Projekt gracza czeka z boku i wraca po samouczku.

use crate::app::{App, Tab};
use crate::model::{boat, order, report::Report, salvo, shot::Wave, trial::*, *};
use crate::paint::{alpha, Weight::*};
use crate::ui::*;
use super::orders;

pub struct Step {
    pub text: &'static str,
    /// Zakladka, na ktorej dzieje sie krok.
    pub tab: Tab,
    /// Poczatek nazwy przycisku do pokazania; liczy sie pierwszy, ktory jest na ekranie.
    pub show: &'static [&'static str],
    /// Kiedy krok jest zrobiony. Bez warunku gracz stuka „Dalej”.
    pub done: Option<fn(&App) -> bool>,
    /// Gracz zrobil swoje i zostalo czekanie: ramka przechodzi na przyspieszenie czasu.
    pub wait: Option<fn(&App) -> bool>,
    /// Liczba, ktora zmienia sie w czasie kroku.
    pub live: Option<fn(&App) -> String>,
    /// Skutek kroku; otwiera nastepna karte.
    pub news: Option<fn(&App) -> String>,
    /// Krok pokazuje blad, ktory warto raz zobaczyc.
    pub bad: bool,
    /// Strata okretu jest w planie, wiec nie przerywa samouczka.
    pub crash: bool,
}
const S: Step = Step { text: "", tab: Tab::Trial, show: &[], done: None, wait: None, live: None, news: None, bad: false, crash: false };

/// Karta na koniec: co sie udalo, co gracz juz umie i gdzie sie to przyda.
pub struct End { pub text: fn(&App) -> String, pub know: [&'static str; 3], pub next: &'static str }

pub struct Lesson {
    /// Nazwa w zapisie: nie zmieniac.
    pub id: &'static str,
    pub name: &'static str,
    pub brief: &'static str,
    pub start: fn() -> Project,
    pub steps: &'static [Step],
    pub end: End,
}

/// Spokojne morze, na ktorym winda zawsze dziala.
pub const SEA: Sea = Sea { wave: Wave { height: 0.8, period: 6.0 }, bottom: 400.0, ice: 0.0, strip: WIDE };

fn trial(a: &App, f: impl Fn(&Trial) -> bool) -> bool { a.trial.as_ref().is_some_and(|v| f(&v.t)) }
fn tell(a: &App, f: impl Fn(&Trial) -> String) -> String { a.trial.as_ref().map_or(String::new(), |v| f(&v.t)) }
fn aimed(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && a.trial.as_ref().is_some_and(|v| (low..=high).contains(&v.aim_depth)) }
/// Okret wisi na glebokosci z tego przedzialu.
fn at(a: &App, low: f64, high: f64) -> bool { aimed(a, low, high) && a.trial.as_ref().is_some_and(|v| v.there()) }
fn asked(a: &App, row: usize) -> bool { a.trial.as_ref().is_some_and(|v| v.asked == row) }
/// Tyle rur juz ruszylo.
fn fired(a: &App, n: usize) -> bool { trial(a, |t| t.tubes.iter().filter(|q| **q != TubeState::Ready).count() >= n) }
fn flew(a: &App) -> bool { trial(a, |t| t.flights.iter().any(order::flew)) }
/// Zadana predkosc [wezly].
fn told(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && trial(a, |t| (low - 0.1..=high + 0.1).contains(&(t.orders.speed / KNOT))) }
/// Zadana predkosc jest juz osiagnieta.
fn runs(a: &App, low: f64, high: f64) -> bool { told(a, low, high) && trial(a, |t| (t.v - t.orders.speed).abs() < 0.5 * KNOT) }
fn plate(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && (low - 0.5..=high + 0.5).contains(&(a.project.boat.hull.plate * 1e3)) }
fn long(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && a.design.drag.is_none() && (low - 0.1..=high + 0.1).contains(&a.project.boat.hull.length) }
fn heat(a: &App, low: f64, high: f64) -> bool { a.held.is_none() && a.project.boat.sections.iter().any(|s| matches!(s.kind, SectionKind::Reactor { heat, .. } if (low - 0.1..=high + 0.1).contains(&heat))) }
fn level(a: &App) -> bool { (a.sheet.mass - a.sheet.lift).abs() < 2.0 && a.sheet.trim.to_degrees().abs() < 1.0 }
/// Cala salwa jest juz w powietrzu.
fn empty(a: &App) -> bool { trial(a, |t| t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_)))) }
/// Po tylu sekundach od pekniecia widac juz zgniecione przedzialy.
fn wreck(a: &App) -> bool { trial(a, |t| t.lost.is_some_and(|l| t.time - l.time > 7.0)) }

fn heard(a: &App) -> String {
    tell(a, |t| { let m = boat::heard(boat::total(&t.noise())); if m > 1500.0 { format!("{} km", num(m / 1e3, 1)) } else { format!("{} m", num(m, 0)) } })
}
/// O ile metrow opadnie okret w czasie salwy i o ile stopni sie pochyli.
fn cast(a: &App) -> (f64, f64) { a.trial.as_ref().map_or((0.0, 0.0), |v| { let f = salvo::forecast(&v.t); (f.down.max(f.up), f.pitch.to_degrees()) }) }
fn sinks(a: &App) -> String { let d = cast(a).0; format!("{} m", num(d, if d < 3.0 { 1 } else { 0 })) }
fn price(a: &App) -> String { format!("{} mln", num(a.sheet.price, 0)) }
fn range(a: &App) -> String { format!("{} km", num(a.sheet.rocket.range, 0)) }
/// Czego brakuje do rownowagi.
fn off(a: &App) -> String { let d = a.sheet.mass - a.sheet.lift; format!("za {} o {} t", if d > 0.0 { "ciężki" } else { "lekki" }, num(d.abs(), 0)) }
fn verdict(a: &App) -> String { tell(a, |t| Report::of(t, None).text()) }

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

/// Strzal spod wody, taki sam na koncu kilku samouczkow.
const DIVE: Step = Step { show: &["Przewiń do celu", "Pokrywa na 25 m"], done: Some(|a| at(a, 22.0, 45.0)), ..S };
const FIRE: Step = Step { show: &["Odpal"], done: Some(|a| fired(a, 1)), ..S };
const WATCH: Step = Step { done: Some(flew), ..S };

pub const ALL: [Lesson; 7] = [
    Lesson {
        id: "zanurzenie",
        name: "Zanurz się i wróć",
        brief: "Pierwszy rejs: zejdź na 60 m, wróć i wystrzel rakietę z windy.",
        start: Project::first,
        steps: &[
            Step { show: &["Głębokość"], done: Some(|a| aimed(a, 40.0, 100.0)), text: "Zejdziesz na 60 m, wrócisz i wystrzelisz rakietę. Okręt leży na wodzie, bo w zbiornikach balastowych ma powietrze. Ustaw suwak Głębokość na około 60 m.", ..S },
            Step { show: &["Przewiń do celu", "Głębokość"], done: Some(|a| at(a, 40.0, 100.0)), text: "Powietrze ucieka górą, woda wchodzi dołem i okręt robi się coraz cięższy. Popatrz chwilę, a potem stuknij Przewiń do celu.", ..S },
            Step { show: &["Naprężenie kadłuba"], done: Some(|a| asked(a, 4)), text: "Im głębiej, tym mocniej woda ściska kadłub. Stuknij Naprężenie kadłuba, a gra pokaże rachunek.", news: Some(|a| tell(a, |t| format!("To {}% tego, co wytrzyma kadłub.", num(100.0 * t.depth / t.sheet.crush, 0)))), ..S },
            Step { show: &["Skąd ta liczba?"], text: "Przy 100% kadłub pęka. Tak samo możesz zapytać o każdą liczbę w tym panelu.", ..S },
            Step { show: &["Przewiń do celu", "Wynurz się"], done: Some(|a| a.trial.as_ref().is_some_and(|v| v.aim_depth <= 0.0 && v.there())), text: "Czas wracać. Stuknij Wynurz się: pompy wyrzucą wodę za burtę i okręt zrobi się lekki. Potem przewiń do celu.", ..S },
            Step { text: "Okręt znów leży na wodzie. Ta rakieta startuje tylko stąd, bo wynosi ją winda. Stuknij Odpal 1.", ..FIRE },
            Step { show: &["20×"], live: Some(|a| tell(a, |t| t.tubes.iter().find_map(|q| if let TubeState::Busy { left, .. } = q { Some(format!("Do startu zostało {} s.", num(*left, 0))) } else { None }).unwrap_or("Silnik pracuje!".into()))), text: "Winda jedzie 4 minuty, więc czas płynie szybciej. Przy starcie gra sama zwolni.", ..WATCH },
        ],
        end: End {
            text: |a| format!("Rakieta leci na {}, a okręt wrócił cały.", range(a)),
            know: ["zanurzyć okręt i wrócić na powierzchnię", "przewinąć czas do celu", "sprawdzić, skąd bierze się każda liczba"],
            next: "Tyle wystarczy na zadanie Pierwsze zanurzenie.",
        },
    },
    Lesson {
        id: "projekt",
        name: "Wzmocnij kadłub",
        brief: "Zobacz, jak pęka za słaby kadłub, popraw projekt i zejdź tam jeszcze raz.",
        start: Project::first,
        steps: &[
            Step { show: &["Przewiń do celu", "Głębokość"], done: Some(|a| trial(a, |t| t.events.iter().any(|e| matches!(e.1, Event::Leak(_))))), bad: true, crash: true, news: Some(|a| tell(a, |t| format!("Przeciek na {} m!", num(LEAK * t.sheet.crush, 0)))), text: "Czy ten okręt zejdzie na 155 m? Sprawdź: ustaw Głębokość na około 155 m i przewiń do celu. Gdy kadłub zatrzeszczy, przewijanie stanie. Stuknij je wtedy znowu.", ..S },
            Step { show: &["20×"], done: Some(|a| wreck(a) || trial(a, |t| t.crushed.is_none() && t.surfaced())), bad: true, crash: true, news: Some(|a| tell(a, |t| t.lost.map_or("Tym razem okręt wrócił, ale kadłub ciekł.".into(), |l| format!("Kadłub pękł na {} m.", num(l.depth, 0))))), text: "Woda wpada do środka i ciągnie okręt w dół. Przyspiesz czas i zobacz, co będzie.", ..S },
            Step { show: &["Popraw"], done: Some(|a| a.tab == Tab::Design), crash: true, text: "Na próbie można stracić okręt bez żadnej kary. Teraz go popraw: stuknij Popraw.", ..S },
            Step { tab: Tab::Design, show: &["Grubość poszycia", "Kadłub i kiosk"], done: Some(|a| plate(a, 22.0, 26.0)), news: Some(|a| format!("Kadłub pęknie dopiero na {} m, ale okręt jest {}.", num(a.sheet.crush, 0), off(a))), text: "Kadłub trzyma tyle, ile ma stali. Zwiększ Grubość poszycia z 18 do 22 mm i patrz na pasek wytrzymałości.", ..S },
            Step { tab: Tab::Design, show: &["Równoważ ołowiem"], done: Some(level), text: "Taki okręt by tonął. Na dnie kadłuba leży ołów, więc wystarczy zdjąć jego część. Stuknij Równoważ ołowiem, a gra to policzy.", ..S },
            Step { tab: Tab::Design, show: &["Wypłyń na próbę"], done: Some(|a| a.tab == Tab::Trial), text: "Ciężar znów równa się wyporowi, więc okręt zawiśnie w wodzie. Wypłyń na próbę.", ..S },
            Step { show: &["Przewiń do celu", "Głębokość"], done: Some(|a| at(a, 145.0, 165.0)), text: "Zejdź jeszcze raz na około 155 m. Gdy przewijanie stanie, stuknij je znowu.", ..S },
        ],
        end: End {
            text: |a| tell(a, |t| format!("Kadłub trzeszczy, ale trzyma. Jesteś na {} m, a za wzmocnienie płacisz {} mln.", num(t.depth, 0), num(t.sheet.price.round() - Project::first().sheet().price.round(), 0))),
            know: ["znaleźć w projekcie to, co zawiodło", "wzmocnić kadłub", "zrównoważyć okręt ołowiem"],
            next: "W zadaniu Pierwsze zanurzenie zdobędziesz tak medal Popis.",
        },
    },
    Lesson {
        id: "strzal",
        name: "Strzał spod wody",
        brief: "Dwie rakiety: jedna w pędzie, druga po zatrzymaniu. Zobacz, co robi z nimi prąd wody.",
        start: Project::under,
        steps: &[
            Step { text: "Ten okręt strzela bez wynurzania: powietrze wypycha rakietę, a silnik rusza nad falą. Stuknij Pokrywa na 25 m, a potem Przewiń do celu.", ..DIVE },
            Step { show: &["Prędkość"], done: Some(|a| runs(a, 15.0, 19.0)), wait: Some(|a| told(a, 15.0, 19.0)), text: "Najpierw błąd, który warto raz zobaczyć. Ustaw Prędkość na 16 węzłów. Okręt rozpędza się minutę, więc przyspiesz czas.", news: Some(|a| tell(a, |t| format!("Okręt płynie {} w.", num(t.v / KNOT, 0)))), ..S },
            Step { text: "Odpal zrobił się pomarańczowy, a pod nim jest powód. Odpal mimo to i patrz na rakietę.", ..FIRE },
            Step { bad: true, done: Some(|a| trial(a, |t| t.flights.first().is_some_and(|f| matches!(f.phase, Phase::Done(_))))), news: Some(verdict), text: "Powietrze wypycha rakietę z rury, a prąd wody od razu ją przechyla.", ..S },
            Step { show: &["Prędkość"], done: Some(|a| told(a, 0.0, 8.0) && trial(a, |t| t.v < 8.0 * KNOT)), wait: Some(|a| told(a, 0.0, 8.0)), text: "Masz jeszcze jedną rakietę. Ustaw Prędkość na 0 i poczekaj, aż okręt zwolni.", ..S },
            Step { done: Some(|a| fired(a, 2)), text: "Przycisk znów jest żółty, więc nic nie grozi. Odpal drugą rakietę.", ..FIRE },
            Step { text: "Otwiera się pokrywa, potem idzie powietrze. Silnik zapali się dopiero nad falą.", ..WATCH },
        ],
        end: End {
            text: |a| tell(a, |t| format!("Rakieta leci na {}. Powietrza w butlach starczy jeszcze na {}.", range(a), plural((t.air / t.need(t.project.tubes().map_or(0.0, |q| q.2.pressure))) as i64, "strzał", "strzały", "strzałów"))),
            know: ["ustawić pokrywę na głębokość strzału", "zwolnić przed strzałem", "czytać ostrzeżenie pod przyciskiem Odpal"],
            next: "Przyda się w zadaniach Korek i Spod fali.",
        },
    },
    Lesson {
        id: "budzet",
        name: "Taniej, a tak samo dobrze",
        brief: "Zetnij cenę okrętu z 238 do 190 mln i sprawdź, czy dalej strzela.",
        start: Project::under,
        steps: &[
            Step { tab: Tab::Design, show: &["Reaktor"], done: Some(|a| matches!(a.design.chosen, Some(boat::Owner::Section(id)) if a.project.boat.sections.iter().any(|s| s.id == id && matches!(s.kind, SectionKind::Reactor { .. })))), text: "W zadaniu Spod fali medal Oszczędny jest za okręt do 190 mln, a ten kosztuje 238. Najdroższy jest reaktor: wybierz go z listy.", ..S },
            Step { tab: Tab::Design, show: &["Moc cieplna", "Reaktor"], done: Some(|a| heat(a, 34.0, 36.0)), news: Some(|a| format!("Koszt: {}. Okręt nadal popłynie {} w.", price(a), num(a.sheet.speed / KNOT, 0))), text: "Ten okręt potrafi płynąć 26 węzłów, a strzela się najwyżej przy 12. Zmniejsz Moc cieplną do 36 MW i patrz na Koszt.", ..S },
            Step { tab: Tab::Design, show: &["Długość części walcowej", "Kadłub i kiosk"], done: Some(|a| long(a, 48.0, 52.0)), news: Some(|a| format!("Koszt: {}. Okręt jest {}.", price(a), off(a))), text: "Mniejszy reaktor zostawił puste miejsce. Wybierz Kadłub i kiosk i skróć Długość części walcowej do 50 m: ubędzie stali.", ..S },
            Step { tab: Tab::Design, show: &["Równoważ ołowiem"], done: Some(level), text: "Za lekki okręt się nie zanurzy. Ołów prawie nic nie kosztuje, więc stuknij Równoważ ołowiem.", ..S },
            Step { tab: Tab::Design, show: &["Wypłyń na próbę"], done: Some(|a| a.tab == Tab::Trial), text: "Czy tańszy okręt robi to samo? Wypłyń na próbę.", ..S },
            Step { text: "Stuknij Pokrywa na 25 m, a potem Przewiń do celu.", ..DIVE },
            Step { text: "Okręt wisi w wodzie i przycisk jest żółty. Odpal.", ..FIRE },
            Step { text: "Rakieta, rura i powietrze są te same co przedtem.", ..WATCH },
        ],
        end: End {
            text: |a| format!("Ten sam strzał na {} za {} zamiast 238.", range(a), price(a)),
            know: ["znaleźć najdroższą część okrętu", "dobrać moc do zadania", "skrócić kadłub, gdy jest w nim luz"],
            next: "W zadaniu Spod fali dostaniesz za taki okręt medal Oszczędny.",
        },
    },
    Lesson {
        id: "rakieta",
        name: "Rakieta na dwa człony",
        brief: "Cel leży 2000 km stąd, a rakieta doleci na 1374. Przebuduj ją, zmieść w okręcie i odpal.",
        start: Project::under,
        steps: &[
            Step { tab: Tab::Rocket, show: &["2 człony"], done: Some(|a| a.project.rocket.stages.len() == 2), news: Some(|a| format!("Zasięg wzrósł z 1374 do {}.", range(a))), text: "Cel leży 2000 km stąd, a ta rakieta doleci na 1374 km. Wybierz 2 człony: pusty człon odpadnie i drugi silnik nie będzie go już rozpędzał.", ..S },
            Step { tab: Tab::Rocket, show: &["Długość paliwa"], done: Some(|a| a.held.is_none() && a.project.rocket.stages.len() == 2 && (3.75..=4.55).contains(&a.project.rocket.stages[0].length)), news: Some(|a| format!("Rakieta ma {} m i doleci na {}.", num(a.sheet.rocket.length, 1), range(a))), text: "To więcej, niż trzeba, a rakieta mocno wystaje z kadłuba. Skróć paliwo pierwszego członu do około 4 m.", ..S },
            Step { tab: Tab::Rocket, show: &["Projekt"], done: Some(|a| a.tab == Tab::Design), text: "Teraz okręt musi ją unieść. Przejdź do zakładki Projekt.", ..S },
            Step { tab: Tab::Design, show: &["Długość części walcowej", "Kadłub i kiosk"], done: Some(|a| long(a, 58.5, 62.0)), news: Some(|a| format!("Okręt jest {}.", off(a))), text: "Nowa rakieta ciągnie rufę w dół i sam ołów tego nie wyrówna. Wydłuż część walcową do 60 m: większy kadłub uniesie więcej.", ..S },
            Step { tab: Tab::Design, show: &["Równoważ ołowiem"], done: Some(level), text: "Teraz jest zapas wyporu na dodatkowy ołów z przodu. Stuknij Równoważ ołowiem.", ..S },
            Step { tab: Tab::Design, show: &["Wypłyń na próbę"], done: Some(|a| a.tab == Tab::Trial), text: "Okręt znów leży poziomo. Wypłyń na próbę.", ..S },
            Step { text: "Stuknij Pokrywa na 25 m, a potem Przewiń do celu.", ..DIVE },
            Step { text: "Czas odpalić własną rakietę.", ..FIRE },
            Step { text: "Powietrze wypycha ją z rury. Nad falą rusza pierwszy człon.", ..WATCH },
        ],
        end: End {
            text: |a| format!("Twoja rakieta leci na {}. Przedtem było 1374 km.", range(a)),
            know: ["wydłużyć zasięg drugim członem", "skrócić rakietę, żeby mniej wystawała", "poprawić okręt, gdy sam ołów nie wystarcza"],
            next: "Przyda się od zadania Osiem w rzędzie. Lepsze paliwo, Stałe II i III, daje jeszcze więcej.",
        },
    },
    Lesson {
        id: "cisza",
        name: "Płyń po cichu",
        brief: "Boje nasłuchowe słyszą Cię z kilku kilometrów. Zejdź poniżej 600 m.",
        start: loud,
        steps: &[
            Step { show: &["Przewiń do celu", "Głębokość"], done: Some(|a| at(a, 25.0, 38.0)), text: "Boje nasłuchowe czekają na głośne okręty. Popłyniesz tak, żeby nie było Cię słychać z 600 m. Na początek zejdź na około 30 m i przewiń do celu.", ..S },
            Step { show: &["Prędkość"], done: Some(|a| runs(a, 11.0, 14.0)), wait: Some(|a| told(a, 11.0, 14.0)), bad: true, news: Some(|a| format!("Słychać Cię z {}!", heard(a))), text: "Ustaw Prędkość na 12 węzłów, przyspiesz czas i patrz na Słychać z.", ..S },
            Step { show: &["Słychać z"], done: Some(|a| asked(a, 5)), text: "Coś bardzo hałasuje. Stuknij Słychać z, a gra pokaże głośność każdego urządzenia.", ..S },
            Step { show: &["Skąd ta liczba?"], text: "Najgłośniejsza jest kawitacja: śruba kręci się tak szybko, że woda za nią wrze, a bąble pękają z hukiem.", ..S },
            Step { show: &["Przewiń do celu", "Głębokość"], done: Some(|a| at(a, 90.0, 125.0)), news: Some(|a| format!("Kawitacja ucichła, słychać Cię z {}.", heard(a))), text: "Głębiej woda mocniej ściska bąble i nie daje im powstać. Zejdź na około 100 m i przewiń do celu.", ..S },
            Step { show: &["Prędkość"], done: Some(|a| runs(a, 4.0, 8.0)), wait: Some(|a| told(a, 4.0, 8.0)), text: "Teraz najgłośniejsze są maszynownia i woda płynąca wzdłuż kadłuba. Zwolnij do 8 węzłów.", ..S },
        ],
        end: End {
            text: |a| format!("Słychać Cię już tylko z {}. Boje nic nie wykryją.", heard(a)),
            know: ["znaleźć to, co najgłośniej hałasuje", "uciszyć śrubę głębokością", "dobrać prędkość do ciszy"],
            next: "Przyda się w zadaniu Cisza w cieśninie. Śruba z siedmioma piórami jest cicha także na 30 m.",
        },
    },
    Lesson {
        id: "salwa",
        name: "Osiem strzałów z rzędu",
        brief: "Wystrzel osiem rakiet tak, żeby okręt nie opadł i się nie przechylił.",
        start: hasty,
        steps: &[
            Step { news: Some(|a| format!("Okręt opadłby o {} i pochylił się o {}°.", sinks(a), num(cast(a).1, 1))), text: "Osiem rakiet z rzędu, a okręt ma zostać na miejscu. Stuknij Pokrywa na 25 m, a potem Przewiń do celu. Gra policzy salwę naprzód.", ..DIVE },
            Step { show: &["Na zmianę"], done: Some(|a| trial(a, |t| t.project.salvo.order == salvo::orders(&t.sheet.tubes)[2])), news: Some(|a| format!("Pochylenie: już tylko {}°.", num(cast(a).1, 1))), text: "Do pustych rur wlewa się woda. Gdy strzelasz od dziobu, najpierw ciąży jeden koniec. Stuknij Na zmianę: rakiety pójdą na przemian z obu końców.", ..S },
            Step { show: &["Odstęp"], done: Some(|a| a.held.is_none() && trial(a, |t| (30.0..=45.0).contains(&t.project.salvo.gap))), news: Some(|a| format!("Teraz okręt opadnie o {}.", sinks(a))), text: "Między strzałami pompy wyrzucają tę wodę za burtę. 5 sekund to dla nich za mało: ustaw Odstęp na 30 s.", ..S },
            Step { show: &["Prędkość"], done: Some(|a| runs(a, 4.0, 8.0)), wait: Some(|a| told(a, 4.0, 8.0)), news: Some(|a| format!("Teraz okręt opadnie o {}.", sinks(a))), text: "Zadania pozwalają na 5 m. Pomogą stery, ale działają tylko w ruchu: ustaw Prędkość na 5 węzłów.", ..S },
            Step { show: &["Cała salwa"], done: Some(|a| trial(a, |t| !t.queue.is_empty()) || fired(a, 1)), text: "Wszystko gotowe. Stuknij Cała salwa.", ..S },
            Step { show: &["20×"], done: Some(empty), live: Some(|a| tell(a, |t| format!("Wystrzelone: {} z {}. Głębokość ±{} m.", t.flights.len(), t.tubes.len(), num(t.swing.drift(), 1)))), text: "Patrz, jak rury po kolei napełniają się wodą, a okręt zostaje na miejscu. Przerwy możesz przyspieszyć.", ..S },
        ],
        end: End {
            text: |a| tell(a, |t| format!("Rakiety w powietrzu: {}. Okręt opadł najwyżej o {} m.", t.flights.iter().filter(|f| order::flew(f)).count(), num(t.swing.drift(), 1))),
            know: ["sprawdzić salwę, zanim wystrzelisz", "dobrać kolejność i odstęp strzałów", "trzymać głębokość sterami"],
            next: "Przyda się od zadania Osiem w rzędzie aż do końca.",
        },
    },
];

/// Trwajacy samouczek i to, co gracz mial przed nim.
pub struct Run {
    pub which: usize,
    /// Numer kroku; o jeden za ostatnim lezy karta koncowa.
    pub step: usize,
    /// Ile sekund krok jest juz zrobiony, a na koncu ile widac karte.
    ok: f32,
    /// Skutek poprzedniego kroku i czy to zla wiadomosc.
    news: Option<(String, bool)>,
    /// Dlaczego proba sie nie udala.
    why: Option<String>,
    /// Karta u gory, bo na dole zaslonilaby okret.
    up: bool,
    /// Gdzie lezy karta: to, co pod nia, nie reaguje.
    pub card: R,
    back: Back,
}
struct Back { project: Project, order: Option<usize>, trial: Option<super::trial::View> }

pub fn start(a: &mut App, which: usize) {
    let l = &ALL[which];
    let back = Back { project: a.project.clone(), order: a.order.take(), trial: a.trial.take() };
    a.lend((l.start)());
    a.lesson = Some(Run { which, step: 0, ok: 0.0, news: None, why: None, up: false, card: [0.0; 4], back });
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
    let l = &ALL[r.which];
    let Some(step) = l.steps.get(r.step) else { return finish(a, u, r, w, h, dt) };
    let s = u.s;
    let done = step.done.is_some_and(|f| f(a));
    let away = a.tab != step.tab && !done;
    // Zepsuta proba: bez okretu albo bez rakiet nie da sie zrobic nastepnego kroku.
    let spent = |t: &Trial| t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(e) if e != Fate::Flew));
    let broken = !away && !step.crash && step.tab == Tab::Trial && trial(a, |t| t.crushed.is_some() || !t.flights.is_empty() && spent(t));
    // Nowa proba cofa samouczek do pierwszego kroku tego wyjscia w morze.
    let first = l.steps[..r.step].iter().rposition(|q| q.tab != Tab::Trial).map_or(0, |i| i + 1);
    let fresh = a.tab == Tab::Trial && a.trial.as_ref().is_some_and(|v| !v.paused && v.t.time < 0.5 && v.t.events.is_empty() && v.t.flights.is_empty());
    if step.tab == Tab::Trial && fresh && r.step > first { (r.step, r.ok, r.news, r.why) = (first, 0.0, None, None); a.lesson = Some(r); return }
    let done = done && !broken;
    r.ok = if done { r.ok + dt } else { 0.0 };
    // Przyczyne liczy sie raz, bo raport powtarza strzaly.
    if !broken { r.why = None } else if r.why.is_none() { r.why = Some(verdict(a)) }

    let names = [(Tab::Orders, "Zadania"), (Tab::Design, "Projekt"), (Tab::Rocket, "Rakieta"), (Tab::Trial, "Próba")];
    let back = names.iter().find(|n| n.0 == step.tab).map_or("", |n| n.1);
    let text = if away { format!("Wróć do zakładki {back}, żeby dokończyć samouczek.") } else if let Some(t) = &r.why { format!("{t} Stuknij Od nowa i spróbuj jeszcze raz.") } else { step.text.to_string() };
    let text = tie(&text);
    let wait = step.wait.is_some_and(|f| f(a));
    let show: Vec<&str> = if away { vec![back] } else if broken { vec!["Od nowa"] } else if wait { vec!["20×"] } else { step.show.to_vec() };
    if !done {
        let fast = a.trial.as_ref().is_some_and(|v| v.rate == 20.0 && !v.paused);
        let mark = show.iter().find_map(|n| u.marks.iter().zip(&u.rooms).find(|m| m.0.1.starts_with(n)));
        // Czas juz plynie najszybciej, wiec nie ma czego stukac.
        if let Some((m, room)) = mark.filter(|m| !(fast && m.0.1 == "20×")).map(|(m, q)| (m.0, *q)) { point(u, m, room, a.time) }
    }

    let news = r.news.clone().filter(|_| !away && !broken);
    let live = step.live.filter(|_| !away && !broken).map(|f| f(a));
    let (x, wide, f) = place(a, u, w, h);
    let inner = wide - 32.0 * s;
    let px = 15.0 * s;
    let rows = |u: &mut Ui, t: Option<&str>| t.map_or(0, |t| u.p.lines(t, px, inner)) as f32;
    let n = rows(u, Some(&text)) + rows(u, news.as_ref().map(|q| q.0.as_str())) + rows(u, live.as_deref());
    let tall = w < h * 0.9;
    let mut high = (32.0 + 20.0 * n + 50.0) * s;
    let mut y = r.stand(a, f, high, f[1] + 84.0 * s, tall, s);
    // Wyzsza karta przecielaby podpis wykresu rownowagi, wiec zakrywa go caly.
    let chart = f[1] + 0.565 * f[3];
    if tall && a.tab == Tab::Design && y < chart + 52.0 * s { let top = y.min(chart - 2.0 * s); high += y - top; y = top }
    r.card = [x, y, wide, high];
    let glad = if step.bad { ACCENT } else { GREEN };
    u.p.rect(x, y, wide, high, 10.0 * s, NIGHT.back);
    u.p.frame(x, y, wide, high, 10.0 * s, 2.0 * s, if done { glad } else { ACCENT });
    let tx = x + 16.0 * s;
    u.p.text(tx, y + 21.0 * s, &format!("{}, krok {} z {}", l.name, r.step + 1, l.steps.len()), 12.5 * s, Medium, NIGHT.sub);
    // Postep: po jednej kresce na krok.
    let bar = 11.0 * s;
    for i in 0..l.steps.len() {
        let bx = x + wide - 16.0 * s - (l.steps.len() - i) as f32 * bar + 3.0 * s;
        u.p.rect(bx, y + 15.0 * s, bar - 3.0 * s, 4.0 * s, 1.0 * s, if i < r.step || i == r.step && done { GREEN } else if i == r.step { ACCENT } else { NIGHT.edge });
    }
    let mut c = y + 43.0 * s;
    if let Some((t, bad)) = &news { c = u.p.wrap(tx, c, inner, t, px, if *bad { ACCENT } else { GREEN }) }
    c = u.p.wrap(tx, c, inner, &text, px, NIGHT.text);
    if let Some(t) = &live { u.p.wrap(tx, c, inner, t, px, GREEN); }
    let by = y + high - 41.0 * s;
    let look = std::mem::replace(&mut u.l, NIGHT);
    let quit = u.button([tx, by, 104.0 * s, 31.0 * s], "Zakończ", false);
    let next = [x + wide - 146.0 * s, by, 130.0 * s, 31.0 * s];
    let mut on = r.ok > 0.9;
    if done { u.p.center(next[0] + next[2] / 2.0, next[1] + 20.5 * s, if step.bad { "Zrobione" } else { "Dobrze!" }, 15.0 * s, Bold, glad) } else if step.done.is_none() && !away && !broken { on |= u.button(next, "Dalej", true) }
    u.l = look;
    if on {
        (r.step, r.ok) = (r.step + 1, 0.0);
        r.news = if r.step < l.steps.len() { step.news.map(|f| (tie(&f(a)), step.bad)) } else { a.learn(r.which); Some((tie(&(l.end.text)(a)), false)) };
    }
    a.lesson = Some(r);
    if quit { stop(a) }
}

/// Lewy brzeg karty, jej szerokosc i pole, w ktorym lezy.
fn place(a: &App, u: &Ui, w: f32, h: f32) -> (f32, f32, R) {
    let s = u.s;
    let q = plan(w, h, s, if a.tab == Tab::Rocket { 300.0 } else { 225.0 });
    let f = if a.tab == Tab::Orders { [0.0, 54.0 * s, w, h - 54.0 * s] } else { q.field };
    (f[0] + 10.0 * s, (f[2] - if a.tab == Tab::Trial { 86.0 } else { 20.0 } * s).min(520.0 * s), f)
}
/// Liczba nie rozstaje sie z jednostka na koncu wiersza.
fn tie(t: &str) -> String {
    let mut digit = false;
    t.chars().map(|c| { let q = if c == ' ' && digit { '\u{a0}' } else { c }; digit = c.is_ascii_digit(); q }).collect()
}
impl Run {
    /// Gorny brzeg karty. Na stojacym telefonie karta ustepuje okretowi: idzie na `top`, gdy tam mniej go zaslania.
    fn stand(&mut self, a: &App, f: R, high: f32, top: f32, tall: bool, s: f32) -> f32 {
        // W projekcie na dole lezy wykres rownowagi, wiec na szerokim ekranie karta stoi u gory.
        if a.tab == Tab::Design && !tall { return f[1] + 10.0 * s }
        let low = f[1] + f[3] - high - 10.0 * s;
        let Some(v) = a.trial.as_ref().filter(|_| tall && a.tab == Tab::Trial) else { return low };
        // Rakieta leci nad okretem, wiec w czasie strzalu karta lezy na dole.
        if v.t.flights.iter().any(|q| !matches!(q.phase, Phase::Done(_))) { self.up = false; return low }
        let k = f[3] / v.high as f32;
        let mid = f[1] + f[3] / 2.0 + (v.t.depth - v.cam[1]) as f32 * k;
        let ro = v.t.sheet.outer as f32 / 2.0;
        let (below, above) = ((mid + ro * k - low).max(0.0), (top + high - (mid - (ro + 6.0) * k)).max(0.0));
        // Zapas, zeby karta nie skakala tam i z powrotem.
        self.up = below > above + if self.up { -12.0 } else { 12.0 } * s;
        if self.up { top } else { low }
    }
}

/// Karta koncowa: wynik, trzy umiejetnosci i co dalej.
fn finish(a: &mut App, u: &mut Ui, mut r: Run, w: f32, h: f32, dt: f32) {
    let s = u.s;
    let l = &ALL[r.which];
    r.ok += dt;
    let (x, wide, f) = place(a, u, w, h);
    let (tx, inner, px) = (x + 16.0 * s, wide - 32.0 * s, 15.0 * s);
    let text = r.news.as_ref().map_or(String::new(), |q| q.0.clone());
    let (n, k) = (u.p.lines(&text, px, inner) as f32, u.p.lines(l.end.next, 13.5 * s, inner) as f32);
    let high = (52.0 + 20.0 * n + 28.0 + 22.0 * 3.0 + 4.0 + 20.0 * k + 48.0) * s;
    let y = r.stand(a, f, high, f[1] + 10.0 * s, w < h * 0.9, s);
    r.card = [x, y, wide, high];
    u.p.rect(x, y, wide, high, 10.0 * s, NIGHT.back);
    u.p.frame(x, y, wide, high, 10.0 * s, 2.0 * s, GREEN);
    let look = std::mem::replace(&mut u.l, NIGHT);
    // Znak wyskakuje i rozrzuca kilka kwadratow.
    let grow = 1.0 + 0.6 * (1.0 - r.ok * 3.0).max(0.0);
    let c = [tx + 10.0 * s, y + 25.0 * s];
    if r.ok < 1.1 {
        for i in 0..18 {
            let (q, far) = (i as f32 * 2.4, 40.0 + (i * 37 % 60) as f32);
            let d = far * (1.0 - (1.0 - r.ok / 1.1).powi(3)) * s;
            let e = 5.0 * s * (1.0 - r.ok / 1.1);
            u.p.rect(c[0] + q.cos() * d - e / 2.0, c[1] + q.sin() * d - e / 2.0, e, e, 0.0, if i % 3 == 0 { ACCENT } else { GREEN });
        }
    }
    orders::tick(u, c[0], c[1], 10.0 * grow * s, &order::State::Done);
    u.p.text(tx + 30.0 * s, y + 31.0 * s, "Samouczek zaliczony", 18.0 * s, Bold, GREEN);
    let mut q = u.p.wrap(tx, y + 60.0 * s, inner, &text, px, NIGHT.text) + 4.0 * s;
    u.p.text(tx, q, "Umiesz już:", 13.0 * s, Medium, NIGHT.sub);
    for t in l.end.know {
        q += 22.0 * s;
        orders::tick(u, tx + 6.0 * s, q - 4.5 * s, 6.0 * s, &order::State::Done);
        u.p.text(tx + 20.0 * s, q, t, 14.0 * s, Medium, NIGHT.text);
    }
    u.p.wrap(tx, q + 26.0 * s, inner, l.end.next, 13.5 * s, NIGHT.sub);
    let by = y + high - 41.0 * s;
    let after = (1..ALL.len()).map(|i| (r.which + i) % ALL.len()).find(|i| !a.learned[*i]);
    let again = u.button([tx, by, 92.0 * s, 31.0 * s], "Jeszcze raz", false);
    let end = x + wide - 16.0 * s;
    let list = u.button([if after.is_some() { tx + 100.0 * s } else { end - 160.0 * s }, by, if after.is_some() { 92.0 } else { 160.0 } * s, 31.0 * s], "Lista zadań", after.is_none());
    let more = after.is_some() && u.button([end - 150.0 * s, by, 150.0 * s, 31.0 * s], "Następny samouczek", true);
    u.l = look;
    let which = r.which;
    a.lesson = Some(r);
    if again || list || more { stop(a) }
    if again { start(a, which) } else if let Some(i) = after.filter(|_| more) { start(a, i) }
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
