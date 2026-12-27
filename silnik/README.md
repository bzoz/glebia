# silnik

Świat z cząstek do gry „Głębia": morze ze swobodną powierzchnią, powietrze i gaz pod wodą, dym, para, ogień,
piana i odłamki. Wszystko liczy się na karcie graficznej (wgpu 24, compute). Fizykę okrętu liczy gra;
silnik dostaje od niej maskę ciał stałych i źródła, a oddaje obraz, ilości wody i siły.

## Umowy

- Miejsca w **metrach**, początek w **lewym górnym rogu** świata, `x` w prawo, **`y` w dół**. Prędkości w m/s tak samo (w górę to minus).
- Świat to przekrój: ilości podajemy na metr głębokości obrazu, więc woda i gaz są w **m²** (1 m² wody = 1000 kg/m).
- Ciśnienie w **barach ponad atmosferę** (na powierzchni morza 0). Temperatura w **°C**.
- Domyślnie 960 x 540 oczek po 0,25 m, czyli 240 x 135 m.
- `World` trzyma własne kopie `Device` i `Queue`; `step` i `draw` same wysyłają polecenia.
- **Ściana, która ma być szczelna, musi mieć w masce co najmniej 2 oczka grubości**: 0,5 m w `HIGH`, 0,75 m w `MEDIUM`, 1 m w `LOW`.
- Prędkość w masce musi zgadzać się z tym, jak ciało naprawdę się przesuwa między klatkami. Szczelność jest sprawdzona do 60 m/s.
- `reset` liczy się w następnym `step`; najpierw `set_sea` i `set_solids`, potem `reset`.

## API

```rust
use silnik::*;

let mut world = World::with(&device, &queue, Setup::HIGH);          // MEDIUM, LOW albo własny Setup; new(.., Size) = 4 cząstki na oczko
world.set_sea(Sea { level: 45.0, waves: 0.8, ..Default::default() });
world.set_solids(&solids);          // &[Solid], w*h oczek wierszami od góry; co klatkę, gdy coś się rusza
world.reset(Some(&fill));           // &[u8] w*h: 0 gaz, 255 woda; None = morze do poziomu, w INTERIOR powietrze

// co klatkę
world.set_solids(&solids);
world.add(Source { at: [120.0, 60.0], half: [1.0, 0.5], matter: Matter::Air, rate: 12.0, v: [0.0, 4.0], temp: 15.0 });
world.step(1.0 / 60.0);             // dzieli na podkroki, gdy dt > 1/60
world.draw(&target_view, target_format, &View::whole(&world, [0.0, 0.0, 1920.0, 1080.0]));
```

### Typy

```rust
pub struct Size { pub w: u32, pub h: u32, pub cell: f32 }           // parzyste w i h
pub struct Setup { pub size: Size, pub per_cell: u32 }              // per_cell: cząstek wody w pełnym oczku, 2..=4
// Setup::HIGH 960x540 po 0,25 m, MEDIUM 640x360 po 0,375 m, LOW 480x270 po 0,5 m: zawsze ten sam świat 240 x 135 m

/// Jedno oczko maski. Prędkość w cm/s, żeby zmieściła się w 16 bitach.
#[repr(C)] pub struct Solid { pub vx: i16, pub vy: i16, pub material: i16, pub body: i16 }
impl Solid { pub fn new(material: i16, body: i16, v: [f32; 2]) -> Self }
pub const OPEN: i16 = 0;        // morze i powietrze
pub const INTERIOR: i16 = -1;   // wnętrze okrętu: też puste, ale rysowane i oświetlane jak wnętrze
pub const STEEL: i16 = 1; pub const FRAME: i16 = 2; pub const ROCKET: i16 = 3; pub const ROCK: i16 = 4; // > 0 = ciało stałe. `Solid::ice()` to lód: tylko rysowany, woda go nie czuje
// body: 0..=15, numer ciała do odczytu sił

pub struct Sea { pub level: f32, pub waves: f32, pub swell: f32, pub wind: f32, pub night: f32 }
// level: głębokość lustra poniżej górnej krawędzi świata [m]; ujemny = lustro ponad oknem (głębokie zanurzenie)
// waves: wysokość fali znacznej [m], wind: wiatr [m/s], night: 0 dzień .. 1 noc

pub enum Matter { Water, Air, Steam, Smoke, Fire }
/// Źródło działające przez najbliższy step(). `rate` w m²/s; ujemny zasysa. Woda pod źródłem gazu jest wypychana.
pub struct Source { pub at: [f32; 2], pub half: [f32; 2], pub matter: Matter, pub rate: f32, pub v: [f32; 2], pub temp: f32 }
/// Wybuch: gaz o podanym nadciśnieniu [bar] w kole o promieniu r, do tego odłamki i iskry.
pub struct Blast { pub at: [f32; 2], pub r: f32, pub bar: f32, pub debris: u32, pub sparks: u32 }
/// Ozdobne cząstki: iskry, odłamki, bąbelki, krople, żarzące się odłamki.
pub enum Mote { Spark, Debris, Bubble, Drop, Ember }
pub struct Burst { pub at: [f32; 2], pub half: [f32; 2], pub what: Mote, pub count: u32, pub v: [f32; 2], pub spread: f32 }
pub struct Light { pub at: [f32; 2], pub r: f32, pub color: [f32; 3] }
```

### Metody

```rust
impl World {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: Size) -> World;
    pub fn with(device: &wgpu::Device, queue: &wgpu::Queue, setup: Setup) -> World;
    pub fn size(&self) -> Size;
    pub fn reset(&mut self, fill: Option<&[u8]>);
    pub fn set_sea(&mut self, sea: Sea);
    pub fn set_solids(&mut self, solids: &[Solid]);
    pub fn set_flow_around(&mut self, body: i16, share: f32); // woda mija to ciało także bokiem, zob. „Opływ kadłuba”
    pub fn solids_texture(&self) -> &wgpu::Texture;      // Rgba16Sint w*h, można rysować wprost zamiast set_solids
    pub fn solids_changed(&mut self);                    // zawołaj, gdy rysujesz w tej teksturze sam
    pub fn shift(&mut self, cells: [i32; 2]);            // przesuwa okno świata o całe oczka (okno jedzie w prawo/w dół)
    pub fn sail(&mut self, by: [f32; 2]);                // przesuwa samo tło [m], woda stoi względem okna: szybki rejs
    pub fn add(&mut self, s: Source);                    // do 56 na krok, nadmiar przepada
    pub fn blast(&mut self, b: Blast);
    pub fn burst(&mut self, b: Burst);
    pub fn set_lights(&mut self, lights: &[Light]);      // do 64, trwałe
    pub fn set_probes(&mut self, rects: &[[f32; 4]]);    // do 64 prostokątów x0,y0,x1,y1 [m], trwałe
    pub fn step(&mut self, dt: f32);
    pub fn readings(&self) -> &[Reading];                // po kolei jak set_probes, spóźnione o 2-4 klatki
    pub fn body(&self, id: usize) -> BodyForce;          // siła płynu na ciało 0..=15, spóźniona tak samo
    pub fn stats(&self) -> Stats;                        // cała woda, cząstki, czasy GPU
    pub fn textures(&self) -> Textures<'_>;              // widoki do własnego rysowania
    pub fn set_art(&mut self, art: Art);                 // obrazy okrętu od gry: tło wnętrza, przód, światła
    pub fn draw(&mut self, target: &wgpu::TextureView, format: wgpu::TextureFormat, view: &View);

    // Tylko poza przeglądarką, do testów i nagrań (czekają na kartę):
    pub fn sync(&mut self);                              // wszystkie pomiary na teraz
    pub fn dump(&self) -> Vec<[f32; 4]>;                 // cząstki wody: x, y, vx, vy
    pub fn read(&self, name: &str) -> Vec<f32>;          // surowa siatka: "alpha", "q"
}

pub struct Reading { pub water: f32, pub open: f32, pub bar: f32, pub v: [f32; 2], pub smoke: f32, pub temp: f32 }
// water: woda [m²], open: miejsce niezajęte przez ciała [m²], bar: średnie nadciśnienie, v: średnia prędkość wody
pub struct BodyForce { pub force: [f32; 2], pub moment: f32 }  // [N/m], moment względem (0,0) [N·m/m]
pub struct Stats { pub water: f32, pub particles: u32, pub gpu: Vec<(&'static str, f32)>, pub total_ms: f32 }

pub struct Textures<'a> {
    pub matter: &'a wgpu::TextureView,  // Rgba16Float w*h: r woda 0..1, g piana/napowietrzenie, b materiał ciała, a wnętrze
    pub flow: &'a wgpu::TextureView,    // Rgba16Float w*h: rg prędkość [m/s], b nadciśnienie [bar], a wirowość
    pub gas: &'a wgpu::TextureView,     // Rgba16Float 2w*2h: r para, g dym, b sadza/kurz, a żar (0..3)
    pub motes: &'a wgpu::TextureView,   // Rgba16Float 2w*2h: ozdobne cząstki, kolor z alfą
    pub light: &'a wgpu::TextureView,   // Rgba16Float w/2*h/2: światło
    pub light_dir: &'a wgpu::TextureView, // skąd przychodzi: rg
}

/// Obrazy od gry, każdy obejmuje cały świat (dowolna rozdzielczość, najlepiej 2w*2h). Barwy liniowe, alfa premnożona.
/// back: za wodą i gazem (ściany wnętrza), front: przed nimi (kadłub, urządzenia), glow: co świeci samo.
/// Silnik oświetla je i nakłada poświatę. Gdy front podany, ciała z maski nie są rysowane.
pub struct Art { pub back: Option<wgpu::TextureView>, pub front: Option<wgpu::TextureView>, pub glow: Option<wgpu::TextureView> }

pub struct View {
    pub rect: [f32; 4],   // wycinek świata x0,y0,x1,y1 [m]
    pub field: [f32; 4],  // pole na docelowej teksturze x,y,w,h [px]; reszta zostaje nietknięta
    pub white: f32,       // mnożnik bieli papieru (1.0 dla SDR)
    pub top: f32,         // ile razy jaśniej od bieli umie ekran (1.0 dla SDR)
}
impl View { pub fn whole(world: &World, field: [f32; 4]) -> View }
```

## Podłączenie do gry

```rust
// Raz. W grze: LOW dla telefonów i kart wbudowanych.
let mut world = World::with(&device, &queue, if weak { Setup::LOW } else { Setup::HIGH });
let size = world.size();
let mut mask = vec![Solid::default(); (size.w * size.h) as usize];

// Maska kadłuba: gra maluje ją od nowa, gdy okręt się rusza. `v` to prędkość okrętu [m/s].
let wall = (2.0 * size.cell).max(0.5);
for (i, m) in mask.iter_mut().enumerate() {
    let p = [(i as u32 % size.w) as f32 + 0.5, (i as u32 / size.w) as f32 + 0.5].map(|x| x * size.cell);
    let (dx, dy) = ((p[0] - ship[0]).abs(), (p[1] - ship[1]).abs());
    *m = match () {
        _ if hole(p) => Solid::default(),                                     // przeciek: po prostu dziura w masce
        _ if dx > 40.0 || dy > 6.0 => Solid::default(),                       // morze
        _ if dx > 40.0 - wall || dy > 6.0 - wall => Solid::new(STEEL, 0, v),  // poszycie, ciało numer 0
        _ => Solid::new(INTERIOR, 0, v),                                      // suche wnętrze
    };
}
world.set_sea(Sea { level: 45.0, waves: 0.8, ..Default::default() });
world.set_solids(&mask);
world.reset(None);                                                            // na początku próby
world.set_probes(&[[ship[0] - 38.0, ship[1] - 5.0, ship[0] - 20.0, ship[1] + 5.0]]);

// Co klatkę: źródła działają przez jeden step().
// Szasowanie balastu: powietrze pod stropem zbiornika, woda uchodzi zaworami dennymi (dziurami w masce).
world.add(Source { at: tank_top, half: [6.0, 0.5], matter: Matter::Air, rate: 14.0, v: [0.0; 2], temp: 15.0 });
// Zalewanie: zassij powietrze u góry zbiornika.
world.add(Source { at: tank_top, half: [6.0, 0.5], matter: Matter::Air, rate: -14.0, v: [0.0; 2], temp: 15.0 });
// Wyrzut: para na dnie wyrzutni pod rakietą, gdy pokrywa jest otwarta.
world.add(Source { at: tube_floor, half: [0.8, 0.5], matter: Matter::Steam, rate: 40.0, v: [0.0, -20.0], temp: 300.0 });
// Silnik rakiety: ogień tuż pod dyszą; kierunek w dół to plus.
world.add(Source { at: nozzle, half: [0.7, 0.5], matter: Matter::Fire, rate: 60.0, v: [0.0, 75.0], temp: 2700.0 });
world.burst(Burst { at: nozzle, half: [0.5, 0.3], what: Mote::Spark, count: 6, v: [0.0, 45.0], spread: 9.0 });

world.step(dt);
world.draw(&target, format, &View::whole(&world, [0.0, 0.0, 1920.0, 1080.0]));
let flooded = world.readings()[0];                                            // z 2-4 klatek wstecz, nigdy nie czeka
let share = flooded.water / flooded.open.max(0.01);                           // jaka część przedziału jest zalana
```

Ilość wody w przedziale, od której zależy los okrętu, niech liczy model gry; obraz wody w silniku to jej ilustracja.

**Opływ kadłuba.** Świat jest płaski, więc sam z siebie okręt pcha wodę jak tłok: przy 3 m/s w górę lustro wybrzusza się
o 9 m. `world.set_flow_around(0, 0.2)` (raz, zaraz po utworzeniu świata) dokłada opływ burtami. Ciśnienie czuje tylko 0,2
prędkości ścian ciała numer 0, a woda, na którą kadłub nachodzi, zjawia się w miejscu, z którego wychodzi. Z pokładu nad
lustrem woda spływa w 2-3 s. Woda w przedziałach, rurach i zbiornikach jedzie z okrętem jak dotąd, rakiety pchają wodę całą
prędkością. Większy ułamek (do 0,5) daje większą falę, `share >= 1` wyłącza.

- Maska musi iść przez `set_solids`, z prędkością zgodną z ruchem; `INTERIOR` to zawsze środek okrętu, `ROCK` nigdy nie jest kadłubem.
- `OPEN` zamknięte między ścianami (rura lub dziura do 4 m, zbiornik pod stropem) liczy się do środka, reszta to morze.
- Woda przenoszona na drugą stronę jest przez chwilę poza światem: zwykle kilka, najwyżej ok. 50 m². `Stats::water` ją liczy,
  `particles` i `dump` nie.
- Do 8 m/s sprawdzone w testach, do 12 m/s obejrzane; szybciej przesuwaj samo tło przez `sail`.

## Przeglądarka

- Wystarcza `Limits::default()` i puste `Features`. Z `TIMESTAMP_QUERY` dochodzą czasy GPU w `stats()`.
- Pomiary przychodzą same, `step` nigdy nie czeka na kartę. `sync`, `dump` i `read` w wasm nie istnieją.
- Shadery nie potrzebują kompilatora w wasm: wiązania czyta mały skaner (`kit::scan`), naga jest tylko w testach.
- Pisząc shadery: Tint nie przepuszcza zwykłego przypisania do `atomic` ani funkcji z wynikiem bez końcowego `return`,
  choć naga oba przyjmuje. Pilnują tego testy w `kit.rs`.

## Czasy GPU

Scena z dziurą w kadłubie, krok 1/60 s razem z obrazem 1920 x 1080 (w przeglądarce 960 x 540), mediana.

| | cząstek | RTX 5080, Vulkan | układ wbudowany RDNA 2, Chrome |
|---|---|---|---|
| `HIGH` | 1,3 mln | 1,6 ms | 83-95 ms |
| `MEDIUM` | 0,58 mln | 0,6 ms | - |
| `LOW` | 0,32 mln | 0,5 ms | 20 ms |
| `LOW`, 2 na oczko | 0,16 mln | 0,4 ms | - |

Na Windows bierz Vulkan: przez DX12 wynik jest ten sam, ale pierwsze zbudowanie potoków trwa dziesiątki sekund.

## Testy i nagrania

```
cargo test -p silnik --release -- --test-threads 1          # ok. 2 minuty; SILNIK_BACKEND=dx12 przełącza kartę na DX12
cargo run -p silnik --release --example proba -- 1 --sekundy 10 --klatki 2,9.5 --siatka 480x270 --na-oczko 2
```
