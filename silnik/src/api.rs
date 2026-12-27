//! Typy, ktorymi gra rozmawia z silnikiem. Metry, y w dol, ilosci w m2 przekroju.

use bytemuck::{Pod, Zeroable};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: u32,
    pub h: u32,
    /// Bok oczka [m].
    pub cell: f32,
}
impl Default for Size {
    fn default() -> Self {
        Size { w: 960, h: 540, cell: 0.25 }
    }
}

/// Dokladnosc swiata. Ruch wody jest strojony w metrach, wiec wszystkie trzy wygladaja tak samo, tylko grubiej.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    pub size: Size,
    /// Czastek wody w pelnym oczku, 2..=4. Mniej to mniej pamieci i liczenia, ale bardziej ziarnista powierzchnia.
    pub per_cell: u32,
}
impl Setup {
    /// 960 x 540 po 0,25 m, do ok. 2 mln czastek, gdy caly swiat jest pod woda.
    pub const HIGH: Setup = Setup { size: Size { w: 960, h: 540, cell: 0.25 }, per_cell: 4 };
    /// 640 x 360 po 0,375 m.
    pub const MEDIUM: Setup = Setup { size: Size { w: 640, h: 360, cell: 0.375 }, per_cell: 4 };
    /// 480 x 270 po 0,5 m: telefony i karty wbudowane. Kadlub w masce musi miec tu 1 m.
    pub const LOW: Setup = Setup { size: Size { w: 480, h: 270, cell: 0.5 }, per_cell: 4 };
}
impl Default for Setup {
    fn default() -> Self {
        Setup::HIGH
    }
}

pub const OPEN: i16 = 0;
pub const INTERIOR: i16 = -1;
pub const STEEL: i16 = 1;
pub const FRAME: i16 = 2;
pub const ROCKET: i16 = 3;
pub const ROCK: i16 = 4;
/// Znak lodu w `vy` pustego oczka, patrz `Solid::ice`.
pub const ICE: i16 = i16::MAX;

/// Jedno oczko maski cial: predkosc [cm/s], material (dodatni = cialo stale), numer ciala.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct Solid {
    pub vx: i16,
    pub vy: i16,
    pub material: i16,
    pub body: i16,
}
impl Solid {
    pub fn new(material: i16, body: i16, v: [f32; 2]) -> Self {
        let c = |x: f32| (x * 100.0).clamp(-32000.0, 32000.0) as i16;
        Solid { vx: c(v[0]), vy: c(v[1]), material, body }
    }
    /// Lod: tylko rysowany. Jako cialo stale plynacy obok lod spychalby przed soba gore wody.
    pub fn ice() -> Self { Solid { vx: 0, vy: ICE, material: OPEN, body: 0 } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    /// Lustro ponizej gornej krawedzi swiata [m]; ujemne = ponad oknem.
    pub level: f32,
    /// Wysokosc fali znacznej [m].
    pub waves: f32,
    /// Ile z tej fali zostalo, od 0 do 1. Zmieniac plynnie wolno tylko to: `waves` zmienia tez dlugosc fali i jej faze.
    pub swell: f32,
    pub wind: f32,
    /// 0 dzien, 1 noc.
    pub night: f32,
}
impl Default for Sea {
    fn default() -> Self {
        Sea { level: 45.0, waves: 0.8, swell: 1.0, wind: 4.0, night: 0.7 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    Water,
    Air,
    Steam,
    Smoke,
    Fire,
}

/// Zrodlo na najblizszy krok. `rate` [m2/s], ujemny zasysa.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub matter: Matter,
    pub rate: f32,
    pub v: [f32; 2],
    pub temp: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub at: [f32; 2],
    pub r: f32,
    /// Nadcisnienie gazu [bar].
    pub bar: f32,
    pub debris: u32,
    pub sparks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mote {
    Spark,
    Debris,
    Bubble,
    Drop,
    /// Odlamek, ktory jeszcze sie zarzy.
    Ember,
}

#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub what: Mote,
    pub count: u32,
    pub v: [f32; 2],
    pub spread: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: [f32; 2],
    pub r: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    pub water: f32,
    pub open: f32,
    pub bar: f32,
    pub v: [f32; 2],
    pub smoke: f32,
    pub temp: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BodyForce {
    pub force: [f32; 2],
    pub moment: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub water: f32,
    pub particles: u32,
    pub gpu: Vec<(&'static str, f32)>,
    pub total_ms: f32,
}

pub struct Textures<'a> {
    pub matter: &'a wgpu::TextureView,
    pub flow: &'a wgpu::TextureView,
    pub gas: &'a wgpu::TextureView,
    pub motes: &'a wgpu::TextureView,
    pub light: &'a wgpu::TextureView,
    pub light_dir: &'a wgpu::TextureView,
}

#[derive(Clone, Default)]
pub struct Art {
    pub back: Option<wgpu::TextureView>,
    pub front: Option<wgpu::TextureView>,
    pub glow: Option<wgpu::TextureView>,
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub rect: [f32; 4],
    pub field: [f32; 4],
    pub white: f32,
    pub top: f32,
}
impl View {
    pub fn whole(world: &crate::World, field: [f32; 4]) -> View {
        let s = world.size();
        View { rect: [0.0, 0.0, s.w as f32 * s.cell, s.h as f32 * s.cell], field, white: 1.0, top: 1.0 }
    }
}
