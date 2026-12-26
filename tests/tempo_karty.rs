//! Dobieranie dokladnosci swiata do karty.
use glebia::app::Pace;

fn feed(p: &mut Pace, lag: f32, n: usize) -> Option<usize> { (0..n).find(|_| p.slow(lag).is_some()) }

#[test]
fn wolna_karta_szybko_schodzi() {
    let mut p = Pace::default();
    assert_eq!(feed(&mut p, 1.0 / 16.0, 200), Some(44));
    // Po zmianie liczy od nowa.
    assert_eq!(feed(&mut p, 1.0 / 16.0, 200), Some(44));
}
#[test]
fn szybka_karta_zostaje() {
    let mut p = Pace::default();
    for i in 0..3000 { assert!(p.slow(if i % 20 == 0 { 0.3 } else { 1.0 / 60.0 }).is_none()) }
}
#[test]
fn chwilowe_obciazenie_nie_psuje_obrazu() {
    let mut p = Pace::default();
    assert_eq!(feed(&mut p, 1.0 / 60.0, 105), None);
    assert_eq!(feed(&mut p, 1.0 / 20.0, 60), None);
    assert_eq!(feed(&mut p, 1.0 / 60.0, 30), None);
    assert_eq!(feed(&mut p, 1.0 / 20.0, 200), Some(89));
}
#[test]
fn nagrywarka_nie_zmienia_dokladnosci() { assert_eq!(feed(&mut Pace::default(), 0.0, 500), None) }
