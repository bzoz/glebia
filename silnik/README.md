# silnik

Świat z cząstek do gry „Głębina": morze ze swobodną powierzchnią, powietrze i gaz pod wodą, dym, para, ogień,
piana i odłamki. Wszystko liczy się na karcie graficznej (wgpu 24, compute). Fizykę okrętu liczy gra;
silnik dostaje od niej maskę ciał stałych i źródła, a oddaje obraz, ilości wody i siły.

## Umowy

- Miejsca w **metrach**, początek w **lewym górnym rogu** świata, `x` w prawo, **`y` w dół**. Prędkości w m/s tak samo (w górę to minus).
- Świat to przekrój: ilości podajemy na metr głębokości obrazu, więc woda i gaz są w **m²** (1 m² wody = 1000 kg/m).
- Ciśnienie w **barach ponad atmosferę** (na powierzchni morza 0). Temperatura w **°C**.
- Domyślnie 960 x 540 oczek po 0,25 m, czyli 240 x 135 m.
- `World` trzyma własne kopie `Device` i `Queue`; `step` i `draw` same wysyłają polecenia.

## API

```rust
use silnik::*;

let mut world = World::new(&device, &queue, Size::default());       // albo Size { w: 640, h: 360, cell: 0.375 }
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

/// Jedno oczko maski. Prędkość w cm/s, żeby zmieściła się w 16 bitach.
#[repr(C)] pub struct Solid { pub vx: i16, pub vy: i16, pub material: i16, pub body: i16 }
impl Solid { pub fn new(material: i16, body: i16, v: [f32; 2]) -> Self }
pub const OPEN: i16 = 0;        // morze i powietrze
pub const INTERIOR: i16 = -1;   // wnętrze okrętu: też puste, ale rysowane i oświetlane jak wnętrze
pub const STEEL: i16 = 1; pub const FRAME: i16 = 2; pub const ROCKET: i16 = 3; pub const ROCK: i16 = 4; // > 0 = ciało stałe
// body: 0..=15, numer ciała do odczytu sił

pub struct Sea { pub level: f32, pub waves: f32, pub wind: f32, pub night: f32 }
// level: głębokość lustra poniżej górnej krawędzi świata [m]; ujemny = lustro ponad oknem (głębokie zanurzenie)
// waves: wysokość fali znacznej [m], wind: wiatr [m/s], night: 0 dzień .. 1 noc

pub enum Matter { Water, Air, Steam, Smoke, Fire }
/// Źródło działające przez najbliższy step(). `rate` w m²/s; ujemny zasysa. Woda pod źródłem gazu jest wypychana.
pub struct Source { pub at: [f32; 2], pub half: [f32; 2], pub matter: Matter, pub rate: f32, pub v: [f32; 2], pub temp: f32 }
/// Wybuch: gaz o podanym nadciśnieniu [bar] w kole o promieniu r, do tego odłamki i iskry.
pub struct Blast { pub at: [f32; 2], pub r: f32, pub bar: f32, pub debris: u32, pub sparks: u32 }
/// Ozdobne cząstki: iskry, odłamki, bąbelki, krople.
pub enum Mote { Spark, Debris, Bubble, Drop }
pub struct Burst { pub at: [f32; 2], pub half: [f32; 2], pub what: Mote, pub count: u32, pub v: [f32; 2], pub spread: f32 }
pub struct Light { pub at: [f32; 2], pub r: f32, pub color: [f32; 3] }
```

### Metody

```rust
impl World {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: Size) -> World;
    pub fn size(&self) -> Size;
    pub fn reset(&mut self, fill: Option<&[u8]>);
    pub fn set_sea(&mut self, sea: Sea);
    pub fn set_solids(&mut self, solids: &[Solid]);
    pub fn solids_texture(&self) -> &wgpu::Texture;      // Rgba16Sint w*h, można rysować wprost zamiast set_solids
    pub fn shift(&mut self, cells: [i32; 2]);            // przesuwa okno świata o całe oczka (okno jedzie w prawo/w dół)
    pub fn add(&mut self, s: Source);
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
