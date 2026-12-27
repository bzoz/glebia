//! Dzwiek: kazdy odglos slychac, nic nie trzeszczy ani nie zostaje po wylaczeniu, a glosnosc idzie za tym, co robi okret.
use glebia::{app::*, model::{order::ALL, *}, sound::*, ui::Input};

fn power(t: &[f32]) -> f32 { (t.iter().map(|q| q * q).sum::<f32>() / t.len() as f32).sqrt() }
/// Najwiekszy skok miedzy sasiednimi probkami.
fn jump(t: &[f32]) -> f32 { t.windows(2).map(|q| (q[1] - q[0]).abs()).fold(0.0, f32::max) }
fn secs(s: &mut Sound, n: f32) -> Vec<f32> { let mut t = vec![0.0; (n * RATE) as usize]; s.fill(&mut t); t }

#[test]
fn kazdy_odglos_slychac_i_cichnie() {
    for k in Kind::ALL {
        let mut s = Sound::default();
        s.play(k, 1.0);
        let t = secs(&mut s, 4.0);
        let top = t.iter().fold(0.0f32, |a, q| a.max(q.abs()));
        println!("{k:?}: szczyt {top:.2}, moc {:.3}, skok {:.2}", power(&t[..RATE as usize / 2]), jump(&t));
        assert!(t.iter().all(|q| q.is_finite()) && (0.12..0.98).contains(&top), "{k:?} {top}");
        assert!(t[0].abs() < 0.1, "{k:?} zaczyna sie trzaskiem");
        assert!(power(&t[(3.2 * RATE) as usize..]) < 1e-3 && s.quiet(), "{k:?} nie cichnie");
    }
}
fn trial(id: &str) -> App {
    let i = ALL.iter().position(|o| o.id == id).unwrap();
    let mut a = App::new();
    a.open(ALL[i].starter());
    a.take(Some(i));
    a.go(Tab::Trial);
    a.trial.as_mut().unwrap().t.due = None;
    a
}
fn play(a: &mut App, n: f32) -> Vec<f32> {
    let mut out = vec![];
    for _ in 0..(n * 30.0) as usize { a.frame(&Input::default(), 1920.0, 1080.0, 1.0 / 30.0); out.extend(secs(&mut a.sound, 1.0 / 30.0)) }
    out
}
#[test]
fn slychac_to_co_robi_okret() {
    let mut a = trial("osiem");
    let v = a.trial.as_mut().unwrap();
    v.t.submerge(60.0);
    v.aim_depth = 60.0;
    let calm = power(&play(&mut a, 4.0)[RATE as usize * 2..]);
    { let t = &mut a.trial.as_mut().unwrap().t; t.v = 22.0 * KNOT; t.orders.speed = t.v; }
    let fast = power(&play(&mut a, 4.0)[RATE as usize * 2..]);
    a.trial.as_mut().unwrap().t.orders.blow = true;
    let blow = power(&play(&mut a, 2.0)[RATE as usize..]);
    println!("cisza {calm:.3}, 22 wezly {fast:.3}, szasowanie {blow:.3}");
    assert!(calm > 0.003 && fast > 1.5 * calm && blow > 1.2 * fast);
    // Inna zakladka i wylacznik daja cisze.
    a.go(Tab::Design);
    assert!(power(&play(&mut a, 6.0)[RATE as usize * 5..]) < 2e-3);
    a.go(Tab::Trial);
    a.sound.on = false;
    a.sound.play(Kind::Boom, 1.0);
    assert!(power(&play(&mut a, 3.0)[RATE as usize * 2..]) < 1e-3);
}
/// Po przewinieciu czasu nie wybucha naraz wszystko, co sie wydarzylo.
#[test]
fn przewiniecie_nie_halasuje() {
    let mut a = trial("osiem");
    play(&mut a, 1.0);
    let t = &mut a.trial.as_mut().unwrap().t;
    t.submerge(30.0);
    t.salvo();
    for _ in 0..600 { t.step(1.0) }
    let q = play(&mut a, 1.0);
    assert!(power(&q) < 0.12, "{}", power(&q));
}
#[test]
fn liczy_sie_szybko() {
    let mut s = Sound::default();
    s.want = Mix { sea: 0.5, deep: 0.5, engine: 0.5, flow: 0.5, froth: 0.5, air: 0.5, leak: 0.5, burn: 0.5 };
    for k in Kind::ALL { s.play(k, 0.5) }
    let t = std::time::Instant::now();
    let q = secs(&mut s, 2.0);
    let share = t.elapsed().as_secs_f32() / 2.0;
    println!("{:.2}% jednego rdzenia, moc {:.2}", share * 100.0, power(&q));
    assert!(share < 0.05 && q.iter().all(|q| q.abs() <= 1.0));
}
/// Zaden odglos ciagly nie zaglusza reszty: glebina najcichsza, silnik rakiety najglosniejszy.
#[test]
fn proporcje() {
    let one = |f: fn(&mut Mix) -> &mut f32| { let mut s = Sound::default(); *f(&mut s.want) = 1.0; power(&secs(&mut s, 8.0)[RATE as usize * 2..]) };
    let q = [("glebina", one(|m| &mut m.deep)), ("maszyny", one(|m| &mut m.engine)), ("fale", one(|m| &mut m.sea)), ("oplyw", one(|m| &mut m.flow)), ("sruba", one(|m| &mut m.froth)), ("przeciek", one(|m| &mut m.leak)), ("powietrze", one(|m| &mut m.air)), ("rakieta", one(|m| &mut m.burn))];
    for (n, p) in q { println!("{n}: {p:.3}") }
    assert!(q.iter().all(|q| (0.03..0.5).contains(&q.1)));
    assert!(q[1..].iter().all(|p| p.1 > q[0].1) && q[..7].iter().all(|p| p.1 < q[7].1));
}
