//! Okret: masa, wypor, rownowaga, wytrzymalosc, predkosc, halas i cena. Wszystko wyliczone z projektu.

use super::{rocket::RocketSheet, shot::Slug, *};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner { Hull, Section(u32), Device(u32), Sonar }

#[derive(Clone, Debug)]
pub struct Part { pub name: &'static str, pub owner: Owner, pub mass: f64, pub x: f64, pub z: f64, pub price: f64 }

/// Przedzial na rysunku: `bow` i `stern` to jego konce na osi x.
#[derive(Clone, Copy, Debug)]
pub struct Room { pub id: u32, pub bow: f64, pub stern: f64, pub need: f64 }

#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub text: String, pub block: bool, pub owner: Owner }

#[derive(Clone, Debug)]
pub struct Sheet {
    pub parts: Vec<Part>,
    pub rooms: Vec<Room>,
    /// Wolne miejsce w czesci walcowej [m], ujemne gdy brakuje.
    pub free: f64,
    /// Masa bez wody w balascie glownym i wypor calkiem zanurzonego [t].
    pub mass: f64,
    pub lift: f64,
    /// Objetosci [m3].
    pub solid: f64,
    pub ballast: f64,
    pub x: f64,
    pub bg: f64,
    /// Kat w zanurzeniu [rad], dodatni dziobem w dol.
    pub trim: f64,
    pub length: f64,
    /// Srednica z kadlubem lekkim i pole przekroju mocnego.
    pub outer: f64,
    pub area: f64,
    pub hump: f64,
    pub crush: f64,
    pub test: f64,
    /// C razy powierzchnia [m2], z garbem.
    pub drag: f64,
    pub surface: f64,
    pub power: f64,
    pub speed: f64,
    pub crew: u32,
    pub rocket: RocketSheet,
    pub slug: Slug,
    pub tubes: Vec<f64>,
    pub tube: [f64; 2],
    /// Zmiana masy okretu po jednym strzale [t].
    pub after: f64,
    pub comp: Tank,
    pub trim_rate: f64,
    pub trim_most: f64,
    /// Zapas powietrza [bar m3].
    pub air: f64,
    pub price: f64,
    pub notes: Vec<Note>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Tank { pub volume: f64, pub pump: f64, pub water: f64, pub x: f64 }

/// Glebokosc zgniecenia rury [m].
pub fn crush(steel: Steel, plate: f64, diameter: f64) -> f64 { 2.0 * steel.data().0 * plate / diameter / (RHO * G) }

/// Jaka czesc kola lezy ponizej wysokosci z (w promieniach, -1..1).
pub fn segment(z: f64) -> f64 {
    let z = z.clamp(-1.0, 1.0);
    ((-z).acos() + z * (1.0 - z * z).sqrt()) / PI
}
/// Zanurzenie walca w jego srednicach, gdy pod woda jest czesc `f`.
pub fn draft(f: f64) -> f64 {
    let (mut lo, mut hi) = (-1.0, 1.0);
    for _ in 0..50 { let m = (lo + hi) / 2.0; if segment(m) < f { lo = m } else { hi = m } }
    (1.0 + lo) / 2.0
}
/// Predkosc [m/s] z mocy na wale [MW] i oporu C razy S [m2].
pub fn speed(power: f64, drag: f64) -> f64 { (2.0 * 0.75 * power * 1e6 / (RHO * 1e3 * drag)).max(0.0).cbrt() }
/// Kiedy sruba zaczyna kawitowac [m/s].
pub fn cavitation(p: Propeller, depth: f64) -> f64 {
    (pressure(depth) * 1e3 / (0.5 * RHO * 1e3 * if p == Propeller::Plain { 31.0 } else { 14.0 })).sqrt()
}
/// Z ilu metrow slychac dzwiek tej glosnosci [dB].
pub fn heard(level: f64) -> f64 { 10f64.powf((level - 70.0) / 20.0) }

/// Ile musi dawac pompa kompensacji [t/s], zeby z zapasem nadazyc za salwa.
pub fn pump_need(after: f64, gap: f64) -> f64 { 1.15 * after.abs() / gap.max(1.0) }

impl Sheet {
    pub fn of(p: &Project) -> Sheet {
        let b = &p.boat;
        let h = &b.hull;
        let (strength, density, steel_price) = h.steel.data();
        let (d, r, l) = (h.diameter, h.diameter / 2.0, h.length);
        let area = PI * r * r;
        let outer = d + 2.0 * h.gap;
        let outer_area = PI * outer * outer / 4.0;
        let volume = area * l + PI * d.powi(3) / 12.0;
        let rocket = p.rocket.sheet();
        let (rows, columns, tube) = p.tubes().map_or((0, 0, None), |(r, c, t)| (r, c, Some(t)));
        let n = (rows * columns) as f64;
        let (dw, lw) = (rocket.diameter + 0.3, rocket.length + 1.0);
        let hump = if n > 0.0 { (lw - 0.95 * d).max(0.0) } else { 0.0 };
        let mut notes: Vec<Note> = vec![];
        let mut note = |block: bool, owner: Owner, text: String| notes.push(Note { text, block, owner });
        let find = |f: fn(&SectionKind) -> bool| b.sections.iter().find(|s| f(&s.kind));
        let heat = b.sections.iter().map(|s| if let SectionKind::Reactor { heat, .. } = s.kind { heat } else { 0.0 }).sum::<f64>();
        let engine = b.sections.iter().find_map(|s| if let SectionKind::Engine { kind } = s.kind { Some(kind) } else { None });
        let power = heat * match engine { None => 0.0, Some(Grade::Quiet) => 0.13, _ => 0.15 };
        let crew = ((40.0 + 2.5 * n + 0.4 * heat) * b.crew).round();

        let mut parts = vec![];
        let mut add = |name, owner, mass: f64, x: f64, z: f64, price: f64| parts.push(Part { name, owner, mass, x, z, price });
        let plate = 1.4 * density * (PI * d * l + 2.76 * area) * h.plate;
        add("Poszycie", Owner::Hull, plate, 0.0, 0.0, 1.5 * plate * steel_price);
        let walls = h.bulkheads as f64 * 0.04 * density * area * d / 10.0;
        add("Grodzie", Owner::Hull, walls, 0.0, 0.0, 0.03 * walls);
        let surface = PI * outer * (l + 2.53 * outer);
        let light = 0.088 * surface;
        add("Kadłub lekki", Owner::Hull, light, -0.02 * l, 0.1 * r, 0.03 * light);
        add("Osprzęt", Owner::Hull, 0.2 * volume, 0.0, 0.0, 0.004 * volume);
        if b.sail_ice { add("Kiosk do lodu", Owner::Hull, 30.0, b.sail, r * 1.4, 6.0) }
        let sonar = if b.big_sonar { 100.0 } else { 30.0 };
        add("Sonar", Owner::Sonar, sonar, l / 2.0 + 0.25 * d + 1.5, -0.2 * r, 0.25 * sonar);
        add("Śruba", Owner::Hull, if b.propeller == Propeller::Plain { 15.0 } else { 25.0 }, -l / 2.0 - 2.1 * outer, 0.0, if b.propeller == Propeller::Plain { 5.0 } else { 15.0 });
        if b.hover { add("Automat zawisu", Owner::Hull, 5.0, 0.0, 0.0, 12.0) }

        // Przedzialy od dziobu.
        let (mut rooms, mut tubes, mut x) = (vec![], vec![], l / 2.0);
        for s in &b.sections {
            let deck = area * (1.0 - BILGE);
            let (mass, need, z, price) = match &s.kind {
                SectionKind::Reactor { kind, heat } => {
                    let (a, k, c) = [(200.0, 6.0, 1.0), (300.0, 11.0, 1.3), (400.0, 13.0, 1.8)][*kind as usize];
                    let m = a + k * heat;
                    (m, m / 1.2 / area, -0.05 * r, c * heat)
                }
                SectionKind::Engine { kind } => {
                    let (a, k, c) = [(100.0, 18.0, 0.8), (250.0, 25.0, 1.0), (400.0, 40.0, 1.6)][*kind as usize];
                    let m = a + k * power;
                    (m, m / 0.6 / area, -0.1 * r, c * (20.0 + 3.0 * power))
                }
                SectionKind::Crew => (5.0 * crew, 12.0 * crew / deck, 0.15 * r, 0.05 * crew),
                SectionKind::Control => (120.0, 300.0 / deck, 0.15 * r, 35.0),
                SectionKind::Tubes { rows, columns, tube } => {
                    let n = (rows * columns) as f64;
                    let gas = if tube.launch == Launch::Gas { (2.0, 1.5) } else { (0.0, 0.0) };
                    (n * (0.94 * dw * lw + gas.0 + rocket.mass / 1e3), *columns as f64 * (1.6 * dw + 0.8), hump / 2.0, n * (2.0 + 0.2 * lw * dw + gas.1 + rocket.price))
                }
            };
            let long = need + s.slack;
            add(s.kind.name(), Owner::Section(s.id), mass, x - long / 2.0, z, price);
            rooms.push(Room { id: s.id, bow: x, stern: x - long, need });
            if let SectionKind::Tubes { rows, columns, .. } = s.kind {
                for i in 0..rows * columns { tubes.push(x - long * ((i / rows) as f64 + 0.5) / columns as f64) }
            }
            x -= long;
        }
        let free = x + l / 2.0;

        // Zeza.
        let after_dry = RHO * PI * dw * dw / 4.0 * lw - rocket.mass / 1e3;
        let slug = Slug::of(&rocket);
        let after = match tube { None => 0.0, Some(t) if t.launch == Launch::Lift => -rocket.mass / 1e3, Some(t) if t.wet => RHO * slug.volume() - rocket.mass / 1e3, _ => after_dry };
        let (mut comp, mut trim_rate, mut trim_most, mut air, mut bottles) = (Tank::default(), 0.0, 0.0, 0.0, 0.0);
        for q in &b.bilge {
            let (mass, price) = match q.kind {
                DeviceKind::Compensation { volume, pump } => {
                    // Przed sucha salwa zbiornik musi miec wode do oddania, przed mokra wolne miejsce.
                    let full = volume * RHO;
                    let water = (full / 2.0 + n * after / 2.0).clamp(0.1 * full, 0.95 * full);
                    comp = Tank { volume, pump, water, x: q.x };
                    (water, 2.0 + 8.0 * pump)
                }
                DeviceKind::Trim { volume, pump, arm } => {
                    trim_rate += pump * arm;
                    trim_most += volume * RHO / 2.0 * arm;
                    (volume * RHO, 2.0 + 20.0 * pump)
                }
                DeviceKind::Air { volume } => { air += 250.0 * volume; bottles += volume; (1.3 * volume, 0.2 * volume) }
                DeviceKind::Battery { mass } => (mass, 0.15 * mass),
                DeviceKind::Lead { mass } => (mass, 0.0),
            };
            add(q.kind.name(), Owner::Device(q.id), mass, q.x, if matches!(q.kind, DeviceKind::Lead { .. }) { -0.85 * r } else { -0.78 * r }, price);
        }

        let mass: f64 = parts.iter().map(|q| q.mass).sum();
        let mx = parts.iter().map(|q| q.mass * q.x).sum::<f64>() / mass;
        let bg = -parts.iter().map(|q| q.mass * q.z).sum::<f64>() / mass;
        let price = parts.iter().map(|q| q.price).sum();
        let ends = 1.967 * outer_area * outer - PI * d.powi(3) / 12.0;
        let ballast = 0.6 * ends + 0.75 * (outer_area - area) * l;
        let solid = volume + light / 7.85 + n * PI * dw * dw / 4.0 * hump + bottles;
        let lift = RHO * solid;
        let trim = (mx / bg.max(0.02)).atan();
        let crush = 2.0 * strength * h.plate / d / (RHO * G);
        let long = columns as f64 * (1.6 * dw + 0.8);
        let drag = 0.0033 * surface + 0.0033 * 2.0 * hump * long + 0.05 * hump * 0.7 * d;
        let speed = speed(power, drag);

        let tubes_id = find(|k| matches!(k, SectionKind::Tubes { .. })).map_or(Owner::Hull, |s| Owner::Section(s.id));
        if free < -0.01 { note(true, Owner::Hull, format!("Przedziały się nie mieszczą. Brakuje {} m kadłuba.", crate::ui::num(-free, 1))) }
        if engine.is_none() || heat <= 0.0 { note(true, Owner::Hull, "Bez reaktora i maszynowni okręt nie popłynie.".into()) }
        if find(|k| matches!(k, SectionKind::Control)).is_none() { note(true, Owner::Hull, "Brakuje centrali.".into()) }
        if find(|k| matches!(k, SectionKind::Crew)).is_none() { note(true, Owner::Hull, "Brakuje pomieszczeń dla załogi.".into()) }
        let over = mass - lift;
        if over > RHO * ballast * 0.98 { note(true, Owner::Hull, format!("Okręt jest za ciężki o {} t. Zatonie w porcie.", crate::ui::num(over - RHO * ballast, 0))) }
        else if over > 2.0 { note(false, Owner::Hull, format!("W zanurzeniu będzie za ciężki o {} t.", crate::ui::num(over, 0))) }
        else if over < -2.0 { note(false, Owner::Hull, format!("Za lekki o {} t, nie zanurzy się.", crate::ui::num(-over, 0))) }
        if bg < 0.0 { note(true, Owner::Hull, "Środek ciężkości jest za wysoko i okręt się przewróci. Poszerz kadłub.".into()) }
        else if bg < 0.15 { note(false, Owner::Hull, "Może się przewrócić: środek ciężkości jest prawie na środku wyporu. Poszerz kadłub.".into()) }
        if bg > 0.0 && trim.abs() > 1f64.to_radians() {
            note(false, Owner::Hull, format!("Zawiśnie {} w dół o {}°.", if trim > 0.0 { "dziobem" } else { "rufą" }, crate::ui::num(trim.abs().to_degrees(), 0)));
        }
        if let Some(t) = tube {
            if after * n > comp.water + 10.0 { note(false, tubes_id, format!("Po salwie okręt będzie o {} t cięższy, a zbiornik kompensacyjny odda najwyżej {} t.", crate::ui::num(after * n, 0), crate::ui::num(comp.water, 0))) }
            // Kazdy strzal doklada wody, a pompa ma ja oddac przed nastepnym.
            let rate = pump_need(after, p.salvo.gap);
            if n > 2.0 && t.launch != Launch::Lift && rate > comp.pump { note(false, tubes_id, format!("Każdy strzał zmienia ciężar okrętu o {} t. Przy odstępie {} s pompa kompensacji musi dawać {} t/s, a daje {}.", crate::ui::num(after.abs(), 1), crate::ui::num(p.salvo.gap, 0), crate::ui::num((rate * 20.0).ceil() / 20.0, 2), crate::ui::num(comp.pump, 2))) }
            if t.launch == Launch::Air {
                let one = (pressure(20.0) + t.pressure) / 100.0 * PI * dw * dw / 4.0 * lw;
                if one * n > air { note(false, tubes_id, format!("Powietrza starczy na {} z {}.", crate::ui::num((air / one).floor(), 0), crate::ui::plural(n as i64, "strzału", "strzałów", "strzałów"))) }
            }
            if t.launch != Launch::Lift && slug.push(t.pressure) / G > 10.0 { note(false, tubes_id, format!("Wyrzut za mocny dla rakiety: {} g, wytrzyma 10.", crate::ui::num(slug.push(t.pressure) / G, 1))) }
        }
        if rocket.lift < 1.3 { note(false, tubes_id, "Silnik rakiety jest za słaby, żeby ją unieść.".into()) }
        let blow = air / (pressure(crush / 1.5) / 100.0) * RHO;
        if blow < 0.01 * mass { note(false, Owner::Hull, "Z próbnej głębokości sprężone powietrze nie wyniesie okrętu.".into()) }

        Sheet {
            parts, rooms, free, mass, lift, solid, ballast, x: mx, bg, trim, length: l + 3.5 * outer, outer, area, hump, crush, test: crush / 1.5, drag, surface,
            power, speed, crew: crew as u32, rocket, slug, tubes, tube: [dw, lw], after, comp, trim_rate, trim_most, air, price, notes,
        }
    }
    /// Czy okret jest niewywazony, a sam olow to naprawi. Ten sam rachunek co `Project::balance`, bez liczenia calego okretu.
    pub fn uneven(&self, p: &Project) -> bool {
        if (self.mass - self.lift).abs() <= 2.0 && self.trim.abs() <= 1f64.to_radians() { return false }
        let (mut mass, mut turn) = (self.mass, self.mass * self.x);
        for q in &p.boat.bilge { if let DeviceKind::Lead { mass: m } = q.kind { mass -= m; turn -= m * q.x } }
        let lead = self.lift - mass;
        lead > 0.0 && (turn / lead).abs() <= p.boat.hull.length * 0.47
    }
    pub fn blocked(&self) -> bool { self.notes.iter().any(|n| n.block) }
    pub fn part(&self, o: Owner) -> Option<&Part> { self.parts.iter().find(|p| p.owner == o) }
    /// Wysokosc kiosku nad kadlubem lekkim [m].
    pub fn sail(&self) -> f64 { (self.outer * 0.62).clamp(4.5, 7.0) }
    /// Glebokosc pokrywy wyrzutni, gdy os kadluba jest na tej glebokosci.
    pub fn hatch(&self, axis: f64) -> f64 { axis - self.outer / 2.0 - self.hump }

    /// Skladniki halasu [dB]: pompy, maszynownia, oplyw, kawitacja.
    pub fn noise(&self, p: &Project, v: f64, depth: f64) -> [(&'static str, f64); 4] {
        let shaft = 0.5 * RHO * self.drag * v.powi(3) / 0.75 / 1e3;
        let load = (shaft / self.power.max(0.1)).clamp(0.0, 1.0);
        let (mut pumps, mut engine) = (0.0, 0.0);
        for s in &p.boat.sections {
            match s.kind {
                SectionKind::Reactor { kind, .. } => pumps = [128.0, 120.0, 108.0][kind as usize] + 10.0 * load.max(0.2).log10() + if kind == Grade::Quiet && load > 0.3 { 12.0 } else { 0.0 },
                SectionKind::Engine { kind } => engine = [141.0, 135.0, 123.0][kind as usize] + 10.0 * (shaft.max(0.5) / 10.0).log10(),
                _ => {}
            }
        }
        let flow = 120.0 + 60.0 * (v.max(0.25) / 5.0).log10() + 10.0 * (self.surface / 3000.0).log10() + if self.hump > 1.0 { 4.0 } else { 0.0 };
        let limit = cavitation(p.boat.propeller, depth);
        let cav = if v > limit { 145.0 + 60.0 * (v / limit).log10() } else { 0.0 };
        [("pompy reaktora", pumps), ("maszynownia", engine), ("opływ kadłuba", flow), ("kawitacja śruby", cav)]
    }
}
pub fn total(parts: &[(&'static str, f64)]) -> f64 { 10.0 * parts.iter().map(|p| 10f64.powf(p.1 / 10.0)).sum::<f64>().log10() }

impl Project {
    /// Ustawia olow tak, zeby zanurzony okret nic nie wazyl i lezal poziomo. Gdy sie nie da, mowi dlaczego.
    pub fn balance(&mut self) -> Result<(), String> {
        let l = self.boat.hull.length;
        if !self.boat.bilge.iter().any(|q| matches!(q.kind, DeviceKind::Lead { .. })) {
            let id = self.fresh();
            self.boat.bilge.push(Device { id, x: 0.0, kind: DeviceKind::Lead { mass: 0.0 } });
        }
        let mut first = true;
        for q in &mut self.boat.bilge {
            if let DeviceKind::Lead { mass } = &mut q.kind { *mass = 0.0; if !std::mem::take(&mut first) { *mass = -1.0 } }
        }
        self.boat.bilge.retain(|q| !matches!(q.kind, DeviceKind::Lead { mass } if mass < 0.0));
        let s = self.sheet();
        let lead = s.lift - s.mass;
        let q = self.boat.bilge.iter_mut().find(|q| matches!(q.kind, DeviceKind::Lead { .. })).unwrap();
        if lead <= 0.0 { return Err(format!("Okręt już bez ołowiu jest za ciężki o {} t. Wydłuż kadłub albo zdejmij coś ciężkiego.", crate::ui::num(-lead, 0))) }
        let x = -s.x * s.mass / lead;
        q.kind = DeviceKind::Lead { mass: lead };
        q.x = x.clamp(-l * 0.47, l * 0.47);
        if x.abs() > l * 0.47 { return Err(format!("Ołów musiałby leżeć poza kadłubem. {} jest za ciężka: przestaw przedziały.", if s.x < 0.0 { "Rufa" } else { "Dziobowa część" })) }
        Ok(())
    }
    pub fn fresh(&self) -> u32 { 1 + self.boat.sections.iter().map(|s| s.id).chain(self.boat.bilge.iter().map(|q| q.id)).max().unwrap_or(0) }
}
