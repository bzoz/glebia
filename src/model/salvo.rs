//! Zapowiedz salwy: ten sam okret, ta sama proba, tylko policzona naprzod.

use super::{trial::*, *};

/// Gotowe kolejnosci: od dziobu, od srodka na boki i na zmiane z obu koncow.
pub const NAMES: [&str; 3] = ["Od dziobu", "Od środka", "Na zmianę"];
pub fn orders(at: &[f64]) -> [Vec<usize>; 3] {
    let n = at.len();
    let mut bow: Vec<usize> = (0..n).collect();
    bow.sort_by(|a, b| at[*b].total_cmp(&at[*a]).then(a.cmp(b)));
    let mid = at.iter().sum::<f64>() / n.max(1) as f64;
    let away = |i: &usize| ((at[*i] - mid).abs() * 100.0).round();
    let mut inside = bow.clone();
    inside.sort_by(|a, b| away(a).total_cmp(&away(b)).then(a.cmp(b)));
    let ends = (0..n).map(|i| bow[if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 }]).collect();
    [bow, inside, ends]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forecast {
    /// Najwieksze pochylenie bez kolysania fali [rad].
    pub pitch: f64,
    /// Najwieksze wyjscie w gore i zejscie w dol od glebokosci na poczatku [m].
    pub up: f64,
    pub down: f64,
    /// Czas od rozkazu do ostatniego strzalu [s].
    pub time: f64,
    /// Ilu rakietom zabraknie powietrza.
    pub weak: usize,
    /// Kadlub nie wytrzyma.
    pub lost: bool,
}

pub fn forecast(now: &Trial) -> Forecast {
    let mut t = now.clone();
    (t.due, t.more) = (None, None);
    t.events.clear();
    t.flights.clear();
    t.salvo();
    let (start, depth) = (t.time, t.depth);
    let mut f = Forecast::default();
    let over = t.project.tubes().filter(|q| q.2.launch == Launch::Air).map(|q| q.2.pressure);
    // Po ostatnim strzale okret jeszcze przez chwile sie kolysze.
    while t.time - start < 3600.0 && (!t.queue.is_empty() || t.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })) || t.time - start - f.time < 60.0) {
        t.step(0.1);
        for q in std::mem::take(&mut t.flights) {
            f.time = t.time - start;
            if over.is_some_and(|p| (pressure(q.hatch) + p) / 100.0 * t.bore() > q.air) { f.weak += 1 }
        }
        f.pitch = f.pitch.max(t.pitch.abs());
        f.up = f.up.max(depth - t.depth);
        f.down = f.down.max(t.depth - depth);
        if t.crushed.is_some() { f.lost = true; break }
    }
    f
}
