//! The window and the GPU behind it.

use crate::settings::{VSync, Video};
use draw::DrawList;
use render::{Acquired, AtlasImage, PresentMode, Renderer, Screen};
use sdl3::VideoSubsystem;
use sdl3::video::{FullscreenType, Window};
use std::fmt;

/// Fields drop in this order: the surface has to go before the window it draws on.
pub struct Display {
    screen: Screen<'static>,
    pub renderer: Renderer,
    instance: wgpu::Instance,
    pub window: Window,
}

impl fmt::Debug for Display {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Display").field("screen", &self.screen).finish_non_exhaustive()
    }
}

/// Opens the window, hidden until there is something to show.
pub fn open_window(video: &VideoSubsystem, title: &str, size: (u32, u32), fullscreen: bool) -> Result<Window, String> {
    let mut builder = video.window(title, size.0, size.1);
    builder.position_centered().resizable().high_pixel_density().hidden();
    if fullscreen {
        builder.fullscreen();
    }
    let mut window = builder.build().map_err(|e| format!("cannot open a window: {e}"))?;
    // Smaller than this, the menus could not be read. A window manager may still ignore it.
    if let Err(e) = window.set_minimum_size(640, 360) {
        eprintln!("minimum window size: {e}");
    }
    Ok(window)
}

impl Display {
    pub fn new(window: Window, atlas: &AtlasImage, vsync: VSync) -> Result<Display, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = surface::create(&instance, &window)?;
        let size = pixels(&window);
        let renderer =
            pollster::block_on(Renderer::new(&instance, Some(&surface), size, atlas)).map_err(|e| e.to_string())?;
        let screen = Screen::new(&renderer, surface, size, mode(vsync));
        Ok(Display { screen, renderer, instance, window })
    }

    /// Starts the GPU again in the same window, after its device was lost.
    pub fn rebuild(self, atlas: &AtlasImage, vsync: VSync) -> Result<Display, String> {
        let Display { screen, renderer, instance, window } = self;
        drop((screen, renderer, instance));
        Display::new(window, atlas, vsync)
    }

    /// Waits for a frame to draw on. False when there is none now: minimised, hidden or being rebuilt.
    pub fn acquire(&mut self) -> Result<bool, render::Error> {
        self.screen.resize(pixels(&self.window));
        if self.screen.is_lost() {
            match surface::create(&self.instance, &self.window) {
                Ok(surface) => self.screen.replace(&self.renderer, surface),
                Err(e) => {
                    eprintln!("{e}");
                    return Ok(false);
                }
            }
        }
        Ok(self.screen.acquire(&mut self.renderer)? == Acquired::Ready)
    }

    pub fn present(&mut self, list: &DrawList) {
        self.screen.present(&mut self.renderer, list);
    }

    /// Size of the drawing area, in pixels.
    pub fn size(&self) -> [f32; 2] {
        self.screen.size().map(|v| v as f32)
    }

    pub fn is_fullscreen(&self) -> bool {
        self.window.fullscreen_state() != FullscreenType::Off
    }

    pub fn present_mode(&self) -> PresentMode {
        self.screen.present_mode()
    }

    /// Applies the video settings that can change while the game runs.
    pub fn apply(&mut self, video: &Video) {
        self.screen.set_present_mode(&self.renderer, mode(video.vsync));
        if let Err(e) = self.window.set_fullscreen(video.fullscreen) {
            eprintln!("full screen: {e}");
        }
    }
}

fn mode(vsync: VSync) -> PresentMode {
    match vsync {
        VSync::Mailbox => PresentMode::Mailbox,
        VSync::Fifo => PresentMode::Fifo,
        VSync::Off => PresentMode::Immediate,
    }
}

fn pixels(window: &Window) -> [u32; 2] {
    let (w, h) = window.size_in_pixels();
    [w, h]
}

/// The only unsafe code of the game.
mod surface {
    use sdl3::video::Window;

    #[expect(unsafe_code, reason = "wgpu cannot borrow an SDL window safely: it is neither Send nor Sync")]
    pub fn create(instance: &wgpu::Instance, window: &Window) -> Result<wgpu::Surface<'static>, String> {
        // SAFETY: the handles come from a live window. The surface is only ever stored in `Display`, which owns that
        // window and drops the surface before it.
        unsafe {
            let target =
                wgpu::SurfaceTargetUnsafe::from_display_and_window(window, window).map_err(|e| e.to_string())?;
            instance.create_surface_unsafe(target).map_err(|e| format!("cannot draw in the window: {e}"))
        }
    }
}
