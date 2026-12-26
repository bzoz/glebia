#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use glebina::app::App;
use glebina::paint::Press;
use glebina::ui::{Input, Key};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

struct Screen { window: Arc<Window>, surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration, press: Press }

struct Shell { s: Option<Screen>, app: App, input: Input, last: Instant }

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
        KeyCode::Digit1 => Key::One,
        KeyCode::Digit2 => Key::Two,
        KeyCode::Digit3 => Key::Three,
        KeyCode::Digit4 => Key::Four,
        _ => return None,
    })
}

impl Shell {
    fn redraw(&mut self) {
        let Some(s) = &mut self.s else { return };
        // Po przerwie nie nadrabiamy calego czasu naraz.
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        match s.surface.get_current_texture() {
            Ok(t) => {
                self.app.draw(&mut s.press, &self.input, s.config.width, s.config.height, dt, &t.texture.create_view(&Default::default()));
                t.present();
                self.input.settle();
            }
            Err(_) => s.surface.configure(&s.press.device, &s.config),
        }
        s.window.request_redraw();
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.s.is_some() { return }
        let look = Window::default_attributes().with_title("Głębina").with_inner_size(winit::dpi::PhysicalSize::new(1920, 1080)).with_maximized(true);
        let window = Arc::new(el.create_window(look).expect("okno"));
        let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
        let surface = inst.create_surface(window.clone()).expect("powierzchnia");
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        })).expect("karta graficzna z DirectX 12, Vulkan albo Metal");
        let caps = surface.get_capabilities(&ad);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        let press = pollster::block_on(Press::new(&ad, format));
        surface.configure(&press.device, &config);
        window.request_redraw();
        self.last = Instant::now();
        self.s = Some(Screen { window, surface, config, press });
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
            WindowEvent::CursorMoved { position: p, .. } => i.mouse = [p.x as f32, p.y as f32],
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
                if c == KeyCode::F11 {
                    if let Some(s) = &self.s {
                        s.window.set_fullscreen(if s.window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) });
                    }
                } else if let Some(k) = key(c) { i.keys.push(k) }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let el = EventLoop::new().expect("okno");
    let mut shell = Shell { s: None, app: App::new(), input: Input::default(), last: Instant::now() };
    el.run_app(&mut shell).expect("petla okna");
}
