//! Interfejs ma sie liczyc szybko: procesor potrzebuje czasu na okret i czastki.
use glebina::{app::*, ui::*};
#[test]
fn klatka_interfejsu_jest_szybka() {
    let mut a = App::new();
    let i = Input::default();
    for t in [Tab::Design, Tab::Rocket, Tab::Trial] {
        a.go(t);
        a.frame(&i, 1920.0, 1080.0, 0.016);
        let s = std::time::Instant::now();
        for _ in 0..60 { a.frame(&i, 1920.0, 1080.0, 0.016); }
        let ms = s.elapsed().as_secs_f32() * 1000.0 / 60.0;
        println!("{t:?}: {ms:.2} ms");
        if !cfg!(debug_assertions) { assert!(ms < 6.0, "{t:?}: {ms} ms") }
    }
}
