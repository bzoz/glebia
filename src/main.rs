#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use glebia::app::App;
use glebia::{paint::Press, sound};
use glebia::ui::{Input, Key};
use glebia::touch::{Fingers, Phase};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(not(target_arch = "wasm32"))]
use winit::window::Fullscreen;
use winit::window::{Window, WindowId};

/// Strona, w ktorej dziala gra: zaslona z napisem i pamiec przegladarki.
#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window)]
        pub fn gotowe();
        #[wasm_bindgen(js_namespace = window)]
        pub fn blad(t: &str);
        /// Czy strona jest po angielsku; wybor gracza albo jezyk przegladarki.
        #[wasm_bindgen(js_namespace = window)]
        pub fn angielski() -> bool;
        #[wasm_bindgen(js_namespace = window)]
        pub fn mow(english: bool);
        /// Ile probek dzwieku strona chce dostac; zero, dopoki gracz niczego nie dotknal.
        #[wasm_bindgen(js_namespace = window)]
        pub fn brakuje(rate: f32) -> u32;
        #[wasm_bindgen(js_namespace = window)]
        pub fn graj(t: &[f32]);
    }
    pub const NAME: &str = "glebia-projekt";
    pub const MEDALS: &str = "glebia-postep";
    pub const ORDER: &str = "glebia-zadanie";
    pub const LESSONS: &str = "glebia-samouczki";
    pub const SOUND: &str = "glebia-dzwiek";
    // Pamiec bywa wylaczona, na przyklad w trybie prywatnym; gra dziala wtedy bez zapisu.
    fn memory() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
    pub fn load(name: &str) -> Option<String> { memory()?.get_item(name).ok()? }
    pub fn save(name: &str, t: &str) { if let Some(m) = memory() { let _ = m.set_item(name, t); } }
}

struct Screen { window: Arc<Window>, surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration, press: Press, view: wgpu::TextureFormat }

/// Karta dzwiekowa komputera. Gra dokłada probki co klatke, a karta zabiera je w swoim rytmie.
#[cfg(not(target_arch = "wasm32"))]
struct Speaker { queue: Arc<std::sync::Mutex<std::collections::VecDeque<f32>>>, _stream: cpal::Stream }
#[cfg(not(target_arch = "wasm32"))]
impl Speaker {
    /// Bez karty dzwiekowej gra dziala po cichu.
    fn new() -> Option<Speaker> {
        use cpal::traits::*;
        let dev = cpal::default_host().default_output_device()?;
        let set = dev.default_output_config().ok()?;
        if set.sample_format() != cpal::SampleFormat::F32 { return None }
        let (wide, step) = (set.channels() as usize, sound::RATE / set.sample_rate().0 as f32);
        let queue = Arc::new(std::sync::Mutex::new(std::collections::VecDeque::<f32>::new()));
        let from = queue.clone();
        // Karta ma wlasna czestotliwosc, wiec probki sa laczone odcinkami prostych.
        let (mut at, mut a, mut b) = (0.0f32, 0.0f32, 0.0f32);
        let stream = dev.build_output_stream(&set.into(), move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut q = from.lock().unwrap();
            for f in out.chunks_mut(wide) {
                at += step;
                while at >= 1.0 { at -= 1.0; a = b; b = q.pop_front().unwrap_or(b * 0.99) }
                f.fill(a + (b - a) * at);
            }
        }, |e| eprintln!("dzwiek: {e}"), None).ok()?;
        stream.play().ok()?;
        Some(Speaker { queue, _stream: stream })
    }
    fn feed(&self, s: &mut sound::Sound) {
        let n = (sound::RATE * 0.08) as usize;
        let have = self.queue.lock().unwrap().len();
        if have < n { let mut t = vec![0.0; n - have]; s.fill(&mut t); self.queue.lock().unwrap().extend(t) }
    }
}

struct Shell {
    window: Option<Arc<Window>>,
    /// Karta przygotowuje sie w tle i sama odklada tu gotowy ekran.
    ready: Rc<RefCell<Option<Screen>>>,
    s: Option<Screen>,
    app: App,
    input: Input,
    fingers: Fingers,
    last: Instant,
    /// Jezyk, o ktorym strona juz wie.
    #[cfg(target_arch = "wasm32")]
    english: bool,
    /// Czy dzwiek byl wlaczony, gdy ostatnio zapisano wybor.
    #[cfg(target_arch = "wasm32")]
    loud: bool,
    #[cfg(not(target_arch = "wasm32"))]
    speaker: Option<Speaker>,
}

impl Screen {
    async fn new(window: Arc<Window>) -> Result<Screen, String> {
        // W przegladarce WebGPU, a gdy go nie ma, WebGL. Adres z ?gl na koncu wymusza WebGL.
        #[cfg(target_arch = "wasm32")]
        let backends = if web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|q| q.contains("gl")) { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
        #[cfg(not(target_arch = "wasm32"))]
        let backends = glebia::paint::backends();
        let inst = wgpu::util::new_instance_with_webgpu_detection(&wgpu::InstanceDescriptor { backends, ..Default::default() }).await;
        let surface = inst.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let ad = inst.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }).await.ok_or("Brak karty graficznej z WebGPU, WebGL 2, DirectX 12, Vulkan albo Metal.")?;
        let caps = surface.get_capabilities(&ad);
        // Mieszanie kolorow jest liniowe. Plotno przegladarki samo nie umie sRGB, wiec rysujemy przez widok sRGB.
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        let view = format.add_srgb_suffix();
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: if view == format { vec![] } else { vec![view] },
        };
        let press = Press::new(&ad, view).await;
        surface.configure(&press.device, &config);
        Ok(Screen { window, surface, config, press, view })
    }
}

fn key(c: KeyCode) -> Option<Key> {
    Some(match c {
        KeyCode::Space => Key::Space,
        KeyCode::Escape => Key::Escape,
        KeyCode::Delete | KeyCode::Backspace => Key::Delete,
        KeyCode::Enter | KeyCode::NumpadEnter => Key::Enter,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::Tab => Key::Tab,
        KeyCode::KeyZ => Key::Z,
        KeyCode::KeyY => Key::Y,
        KeyCode::KeyD => Key::D,
        KeyCode::KeyR => Key::R,
        KeyCode::KeyF => Key::F,
        KeyCode::KeyM => Key::M,
        KeyCode::Digit1 => Key::One,
        KeyCode::Digit2 => Key::Two,
        KeyCode::Digit3 => Key::Three,
        KeyCode::Digit4 => Key::Four,
        _ => return None,
    })
}

impl Shell {
    fn redraw(&mut self) {
        if self.s.is_none() {
            self.s = self.ready.borrow_mut().take();
            let Some(s) = &mut self.s else { return };
            // Okno moglo zmienic wielkosc, gdy karta sie przygotowywala.
            let size = s.window.inner_size();
            (s.config.width, s.config.height) = (size.width.max(1), size.height.max(1));
            s.surface.configure(&s.press.device, &s.config);
            self.last = Instant::now();
            #[cfg(target_arch = "wasm32")]
            {
                // W przegladarce zaczynamy od sredniej dokladnosci, a na telefonie od najmniejszej.
                let k = s.window.scale_factor();
                self.app.grain = if (size.width.min(size.height) as f64) < 640.0 * k { 2 } else { 1 };
                page::gotowe();
            }
        }
        let Some(s) = &mut self.s else { return };
        self.app.dpi = s.window.scale_factor() as f32;
        // Po przerwie nie nadrabiamy calego czasu naraz.
        self.app.lag = self.last.elapsed().as_secs_f32();
        let dt = self.app.lag.min(0.05);
        self.last = Instant::now();
        match s.surface.get_current_texture() {
            Ok(t) => {
                self.app.draw(&mut s.press, &self.input, s.config.width, s.config.height, dt, &t.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(s.view), ..Default::default() }));
                t.present();
                self.input.settle();
            }
            Err(_) => s.surface.configure(&s.press.device, &s.config),
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(t) = self.app.store() { page::save(page::NAME, &t) }
            if let Some(t) = self.app.store_progress() { page::save(page::MEDALS, &t) }
            if let Some(t) = self.app.store_lessons() { page::save(page::LESSONS, &t) }
            if let Some(t) = self.app.store_order() { page::save(page::ORDER, t) }
            if self.app.english() != self.english { self.english = !self.english; page::mow(self.english) }
            if self.app.sound.on != self.loud { self.loud = !self.loud; page::save(page::SOUND, if self.loud { "tak" } else { "nie" }) }
            let n = page::brakuje(sound::RATE) as usize;
            if n > 0 { let mut t = vec![0.0; n]; self.app.sound.fill(&mut t); page::graj(&t) }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(q) = &self.speaker { q.feed(&mut self.app.sound) }
        s.window.request_redraw();
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return }
        let look = Window::default_attributes().with_title("Głębia");
        #[cfg(not(target_arch = "wasm32"))]
        let look = look.with_inner_size(winit::dpi::PhysicalSize::new(1920, 1080)).with_maximized(true);
        #[cfg(target_arch = "wasm32")]
        let look = {
            use winit::platform::web::WindowAttributesExtWebSys;
            look.with_append(true).with_prevent_default(false)
        };
        let window = Arc::new(el.create_window(look).expect("okno"));
        self.window = Some(window.clone());
        let ready = self.ready.clone();
        let make = async move {
            match Screen::new(window).await {
                Ok(s) => { s.window.request_redraw(); *ready.borrow_mut() = Some(s) }
                #[cfg(target_arch = "wasm32")]
                Err(e) => page::blad(&e),
                #[cfg(not(target_arch = "wasm32"))]
                Err(e) => panic!("{e}"),
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        pollster::block_on(make);
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(make);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let i = &mut self.input;
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => if let Some(s) = self.s.as_mut().filter(|_| size.width > 0 && size.height > 0) {
                (s.config.width, s.config.height) = (size.width, size.height);
                s.surface.configure(&s.press.device, &s.config);
            },
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::ModifiersChanged(m) => (i.ctrl, i.shift) = (m.state().control_key(), m.state().shift_key()),
            WindowEvent::CursorMoved { position: p, .. } => (i.mouse, i.touch) = ([p.x as f32, p.y as f32], false),
            WindowEvent::Touch(t) => {
                let phase = match t.phase { TouchPhase::Started => Phase::Down, TouchPhase::Moved => Phase::Move, TouchPhase::Ended => Phase::Up, TouchPhase::Cancelled => Phase::Lost };
                let dpi = self.window.as_ref().map_or(1.0, |w| w.scale_factor() as f32);
                self.fingers.event(i, t.id, phase, [t.location.x as f32, t.location.y as f32], dpi);
            }
            WindowEvent::MouseWheel { delta, .. } => i.wheel += match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0 },
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => { i.left = down; if down { i.pressed = true } else { i.released = true } }
                    _ => i.pan = down,
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let PhysicalKey::Code(c) = event.physical_key else { return };
                #[cfg(not(target_arch = "wasm32"))]
                if c == KeyCode::F11 {
                    if let Some(s) = &self.s {
                        s.window.set_fullscreen(if s.window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) });
                    }
                }
                if let Some(k) = key(c) { i.keys.push(k) }
            }
            _ => {}
        }
    }
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    // Blad w Rust w przegladarce bylby niemy: pokazuje go strona.
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|e| page::blad(&e.to_string())));
    let el = EventLoop::new().expect("okno");
    #[allow(unused_mut)]
    let mut shell = Shell { window: None, ready: Default::default(), s: None, app: App::new(), input: Input::default(), fingers: Default::default(), last: Instant::now(), #[cfg(target_arch = "wasm32")] english: false, #[cfg(target_arch = "wasm32")] loud: true, #[cfg(not(target_arch = "wasm32"))] speaker: Speaker::new() };
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        if let Some(t) = page::load(page::NAME) { shell.app.restore(&t) }
        if let Some(t) = page::load(page::MEDALS) { shell.app.progress = glebia::model::order::Progress::read(&t) }
        if let Some(t) = page::load(page::LESSONS) { shell.app.restore_lessons(&t) }
        // Dopiero po medalach, bo od nich zalezy, czy zamowienie jest otwarte.
        if let Some(t) = page::load(page::ORDER) { shell.app.restore_order(&t) }
        shell.english = page::angielski();
        shell.app.speak(shell.english);
        shell.loud = page::load(page::SOUND).as_deref() != Some("nie");
        shell.app.sound.on = shell.loud;
        el.spawn_app(shell);
    }
    #[cfg(not(target_arch = "wasm32"))]
    el.run_app(&mut shell).expect("petla okna");
}
