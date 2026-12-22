use draw::DrawList;

use crate::{Error, Renderer};

/// How frames reach the display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentMode {
    /// Each refresh shows the newest finished frame. No tearing, and the frame rate is not capped.
    Mailbox,
    /// Each frame waits for its own refresh. No tearing, frame rate capped to the display's.
    Fifo,
    /// Frames are shown at once, even halfway through a refresh. Lowest latency, may tear.
    Immediate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acquired {
    /// Read the inputs now, then call [`Screen::present`].
    Ready,
    /// Nothing to draw on for now: the window is minimised, hidden, busy, or its surface is lost. Keep running the
    /// game and try again after a short sleep.
    Skip,
}

/// A window's surface, kept usable whatever happens to the window.
///
/// Every frame: `acquire`, read inputs, advance the game, build the draw list, `present`. All the waiting happens in
/// `acquire`, so inputs are read as late as possible.
#[derive(Debug)]
pub struct Screen<'window> {
    /// Held from `acquire` to `present`. A frame that is never presented stays here and serves the next one.
    texture: Option<wgpu::SurfaceTexture>,
    surface: wgpu::Surface<'window>,
    size: [u32; 2],
    wanted: PresentMode,
    used: PresentMode,
    /// The surface must be configured again before the next frame.
    stale: bool,
    lost: bool,
}

impl<'window> Screen<'window> {
    pub fn new(
        renderer: &Renderer,
        surface: wgpu::Surface<'window>,
        size: [u32; 2],
        mode: PresentMode,
    ) -> Screen<'window> {
        let used = supported(mode, &surface.get_capabilities(renderer.adapter()).present_modes);
        Screen { texture: None, surface, size, wanted: mode, used, stale: true, lost: false }
    }

    /// Takes effect at the next `acquire`. Zero is fine.
    pub fn resize(&mut self, size: [u32; 2]) {
        self.stale |= self.size != size;
        self.size = size;
    }

    /// Size in pixels the next acquired frame will have.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Takes effect at the next `acquire`. Returns the mode that will really be used, like `present_mode`.
    pub fn set_present_mode(&mut self, renderer: &Renderer, mode: PresentMode) -> PresentMode {
        let used = supported(mode, &self.surface.get_capabilities(renderer.adapter()).present_modes);
        self.stale |= self.used != used;
        self.wanted = mode;
        self.used = used;
        used
    }

    /// The mode really in use, which differs from the one asked for when the surface does not support it.
    pub fn present_mode(&self) -> PresentMode {
        self.used
    }

    /// True once the window system took the surface away. Every frame is skipped until `replace`.
    pub fn is_lost(&self) -> bool {
        self.lost
    }

    /// Takes a new surface for the same window.
    pub fn replace(&mut self, renderer: &Renderer, surface: wgpu::Surface<'window>) {
        self.texture = None;
        self.surface = surface;
        self.lost = false;
        self.stale = true;
        self.set_present_mode(renderer, self.wanted);
    }

    /// Waits until a frame can be drawn. Fails only when the graphics device itself does.
    pub fn acquire(&mut self, renderer: &mut Renderer) -> Result<Acquired, Error> {
        renderer.check()?;
        if self.lost || self.size.contains(&0) {
            return Ok(Acquired::Skip);
        }
        renderer.catch_up();
        // A surface can go stale again between the configure and the acquire while the window is being dragged.
        for _ in 0..3 {
            if self.stale {
                self.texture = None;
                self.configure(renderer)?;
            }
            if self.texture.is_some() {
                return Ok(Acquired::Ready);
            }
            match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(texture) => self.texture = Some(texture),
                wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                    // Still fine to show: the surface is configured again for the frame after.
                    self.texture = Some(texture);
                    self.stale = true;
                    return Ok(Acquired::Ready);
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    return Ok(Acquired::Skip);
                }
                wgpu::CurrentSurfaceTexture::Outdated => self.stale = true,
                wgpu::CurrentSurfaceTexture::Lost => {
                    renderer.check()?;
                    self.lost = true;
                    return Ok(Acquired::Skip);
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    renderer.check()?;
                    self.stale = true;
                }
            }
        }
        Ok(if self.texture.is_some() { Acquired::Ready } else { Acquired::Skip })
    }

    /// Paints the list on the acquired frame and shows it. Does nothing when no frame was acquired.
    pub fn present(&mut self, renderer: &mut Renderer, list: &DrawList) {
        let Some(texture) = self.texture.take() else {
            return;
        };
        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor { format: Some(renderer.format()), ..Default::default() });
        renderer.resize([texture.texture.width(), texture.texture.height()]);
        renderer.render(list, &view);
        renderer.queue().present(texture);
    }

    fn configure(&mut self, renderer: &Renderer) -> Result<(), Error> {
        let capabilities = self.surface.get_capabilities(renderer.adapter());
        let (format, view_format) = formats(&capabilities.formats)?;
        let largest = renderer.device().limits().max_texture_dimension_2d;
        self.used = supported(self.wanted, &capabilities.present_modes);
        self.surface.configure(
            renderer.device(),
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                color_space: wgpu::SurfaceColorSpace::Auto,
                width: self.size[0].min(largest),
                height: self.size[1].min(largest),
                present_mode: wgpu_mode(self.used),
                desired_maximum_frame_latency: frame_latency(self.used),
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: if format == view_format { vec![] } else { vec![view_format] },
            },
        );
        self.stale = false;
        renderer.check()
    }
}

fn wgpu_mode(mode: PresentMode) -> wgpu::PresentMode {
    match mode {
        PresentMode::Mailbox => wgpu::PresentMode::Mailbox,
        PresentMode::Fifo => wgpu::PresentMode::Fifo,
        PresentMode::Immediate => wgpu::PresentMode::Immediate,
    }
}

/// The closest mode the surface supports. Fifo always is.
fn supported(wanted: PresentMode, available: &[wgpu::PresentMode]) -> PresentMode {
    let choices: &[PresentMode] = match wanted {
        PresentMode::Mailbox => &[PresentMode::Mailbox],
        PresentMode::Fifo => &[],
        PresentMode::Immediate => &[PresentMode::Immediate, PresentMode::Mailbox],
    };
    choices.iter().copied().find(|m| available.contains(&wgpu_mode(*m))).unwrap_or(PresentMode::Fifo)
}

/// Images queued ahead of the display. In Fifo each one adds a refresh of input lag, and a frame fits well within a
/// refresh, so there is only one. Mailbox drops old frames instead of queueing them: it needs three to never wait for
/// the display. [`Renderer::catch_up`] keeps the GPU from falling behind in the modes without a cap.
fn frame_latency(mode: PresentMode) -> u32 {
    match mode {
        PresentMode::Fifo => 1,
        PresentMode::Immediate => 2,
        PresentMode::Mailbox => 3,
    }
}

/// Picks the format of the surface and the format of the views drawn to, which must not convert to sRGB.
pub(crate) fn formats(available: &[wgpu::TextureFormat]) -> Result<(wgpu::TextureFormat, wgpu::TextureFormat), Error> {
    use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba8UnormSrgb};
    [Bgra8Unorm, Rgba8Unorm, Bgra8UnormSrgb, Rgba8UnormSrgb]
        .into_iter()
        .find(|f| available.contains(f))
        .map(|f| (f, f.remove_srgb_suffix()))
        .ok_or_else(|| Error::NoDevice(format!("the window offers no 8-bit format, only {available:?}")))
}

#[cfg(test)]
mod tests {
    use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgb10a2Unorm, Rgba8Unorm, Rgba8UnormSrgb};

    use super::*;

    #[test]
    fn frames_are_never_converted_to_srgb() {
        assert_eq!(formats(&[Bgra8UnormSrgb, Bgra8Unorm]), Ok((Bgra8Unorm, Bgra8Unorm)));
        assert_eq!(formats(&[Rgb10a2Unorm, Rgba8UnormSrgb]), Ok((Rgba8UnormSrgb, Rgba8Unorm)));
        assert!(formats(&[Rgb10a2Unorm]).is_err());
    }

    #[test]
    fn a_mode_falls_back_to_what_the_surface_supports() {
        use PresentMode::{Fifo, Immediate, Mailbox};
        use wgpu::PresentMode as Offered;
        let all = [Offered::Fifo, Offered::Mailbox, Offered::Immediate];
        for mode in [Mailbox, Fifo, Immediate] {
            assert_eq!(supported(mode, &all), mode);
            assert_eq!(supported(mode, &[Offered::Fifo]), Fifo);
        }
        assert_eq!(supported(Immediate, &[Offered::Fifo, Offered::Mailbox]), Mailbox);
        // Tearing is never a fallback: it was not asked for.
        assert_eq!(supported(Mailbox, &[Offered::Fifo, Offered::Immediate]), Fifo);
    }
}
