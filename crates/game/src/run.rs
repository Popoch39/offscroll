//! The game in its window: events, frame pacing, and what the window has to follow.

use crate::app::{App, Go};
use crate::cli::{Mode, Options};
use crate::clock::FrameLimiter;
use crate::devices::Devices;
use crate::display::{self, Display};
use crate::pages::{self, Play};
use crate::replay::Replay;
use crate::report::{Report, Ticks};
use crate::settings::{Store, VSync};
use crate::{setup, speaker};
use audio::Track;
use draw::DrawList;
use input::Layout;
use render::Error;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::{EventPump, GamepadSubsystem};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const TITLE: &str = "Living Ink";

/// What the window asked for since the last frame.
#[derive(Debug, Default)]
struct Asked {
    quit: bool,
    focus_lost: bool,
    fullscreen: bool,
    /// The window went full screen or came back, whoever did it.
    resized: bool,
}

struct Pump {
    events: EventPump,
    gamepads: Option<GamepadSubsystem>,
    asked: Asked,
}

impl Pump {
    fn read(&mut self, devices: &mut Devices) {
        for event in self.events.poll_iter() {
            match &event {
                Event::Quit { .. } => self.asked.quit = true,
                Event::Window { win_event: WindowEvent::CloseRequested, .. } => self.asked.quit = true,
                Event::Window { win_event: WindowEvent::FocusLost | WindowEvent::Minimized, .. } => {
                    self.asked.focus_lost = true;
                }
                Event::Window { win_event: WindowEvent::EnterFullscreen | WindowEvent::LeaveFullscreen, .. } => {
                    self.asked.resized = true;
                }
                Event::KeyDown { scancode: Some(Scancode::F11), repeat: false, .. } => self.asked.fullscreen = true,
                Event::KeyDown { scancode: Some(Scancode::Return), keymod, repeat: false, .. }
                    if keymod.intersects(Mod::LALTMOD | Mod::RALTMOD) =>
                {
                    self.asked.fullscreen = true;
                }
                _ => {
                    let gamepads = &self.gamepads;
                    devices.event(&event, |id| {
                        let id = sdl3::joystick::JoystickId::from(id);
                        gamepads.as_ref()?.open(id).map_err(|e| eprintln!("controller: {e}")).ok()
                    });
                }
            }
        }
    }
}

/// Letters printed on the keyboard, so prompts name the right keys.
fn layout() -> Layout {
    match Keycode::from_scancode(Scancode::Q, Mod::NOMOD, false) {
        Some(Keycode::A) => Layout::Azerty,
        _ => Layout::Qwerty,
    }
}

pub fn run(options: &Options) -> Result<(), String> {
    let started = Instant::now();
    let bench = match options.mode {
        Mode::Bench { seconds, .. } => Some(seconds),
        _ => None,
    };
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| format!("no display: {e}"))?;
    // A game without sound or controllers is still a game.
    let audio = sdl.audio().map_err(|e| eprintln!("no sound: {e}")).ok();
    let gamepads = sdl.gamepad().map_err(|e| eprintln!("no controllers: {e}")).ok();
    let mut pump = Pump { events: sdl.event_pump().map_err(|e| e.to_string())?, gamepads, asked: Asked::default() };

    let mut store = if bench.is_some() { Store::in_memory() } else { Store::open() };
    if bench.is_some() {
        // Not `Off`: a compositor that forbids tearing then holds a full screen game to the display's rate.
        store.settings.video.vsync = VSync::Mailbox;
    }
    // For this run only: the setting comes back before it is saved.
    let forced = options.windowed && std::mem::take(&mut store.settings.video.fullscreen);
    let settings = store.settings.video.clone();
    let window = display::open_window(&video, TITLE, options.size, settings.fullscreen)?;
    let (content, image) = setup::load()?;
    let mut display = Display::new(window, &image, settings.vsync)?;
    let audio = audio.as_ref().filter(|_| bench.is_none());
    let (control, mut speaker) = speaker::open(audio);
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let mut app = App::new(content, store, Devices::new(layout()), control, seed);
    // Controllers already plugged in are announced as events.
    pump.read(&mut app.shared.devices);
    match &options.mode {
        Mode::Match(m) => {
            let plan = setup::plan(m, &app.shared)?;
            app.open(Go::Fight(Box::new(plan)));
        }
        Mode::Replay(path) => {
            let replay = pages::load_replay(path, &app.shared)?;
            println!("{}", verify(&replay, &app));
            app.open(Go::Watch(Box::new(replay)));
        }
        Mode::Bench { seconds, .. } => {
            app.shared.timings = Some(Ticks::new(*seconds as usize * 60 + 600));
            let play = Play::local(&app.shared, setup::bench_plan(&app.shared.content));
            app.show(Box::new(play), Some(Track::Battle));
        }
        _ => app.open(Go::Title),
    }
    display.window.show();
    eprintln!("ready in {} ms", started.elapsed().as_millis());

    let mut report = Report::new(bench.unwrap_or(0));
    let mut list = DrawList::new();
    let mut limiter = FrameLimiter::default();
    let mut last = Instant::now();
    let mut measured: Option<Instant> = None;
    let mut typing = false;
    while !app.quit && !pump.asked.quit {
        limiter.wait(if bench.is_some() { 0 } else { app.shared.store.settings.video.frame_limit });
        let ready = match display.acquire() {
            Ok(ready) => ready,
            Err(Error::DeviceLost) => {
                eprintln!("the graphics device was lost, starting it again");
                display = display.rebuild(&image, app.shared.store.settings.video.vsync)?;
                false
            }
            Err(e) => return Err(e.to_string()),
        };
        let now = Instant::now();
        let elapsed = now - last;
        last = now;
        if elapsed > Duration::ZERO {
            // Smoothed over about a quarter of a second, so it can be read.
            let rate = 1.0 / elapsed.as_secs_f32();
            app.frame_rate += (rate - app.frame_rate) * (elapsed.as_secs_f32() * 4.0).min(1.0);
        }
        pump.read(&mut app.shared.devices);
        // The system may name the keyboard after the window opens, and players switch layouts.
        app.shared.devices.layout = layout();
        if std::mem::take(&mut pump.asked.focus_lost) && bench.is_none() {
            app.focus_lost();
        }
        if let Some(audio) = audio {
            speaker.update(audio, elapsed);
        }
        if std::mem::take(&mut pump.asked.resized) {
            // The window manager has the last word: the options show it, and no other setting undoes it.
            app.shared.store.settings.video.fullscreen = display.is_fullscreen();
        }
        if std::mem::take(&mut pump.asked.fullscreen) {
            // From what the window really is: the window manager may have changed it.
            app.shared.store.settings.video.fullscreen = !display.is_fullscreen();
            app.shared.video_changed = true;
        }
        app.update(elapsed, &mut |devices| pump.read(devices));
        if std::mem::take(&mut app.shared.video_changed) {
            display.apply(&app.shared.store.settings.video);
        }
        if app.wants_text() != typing {
            typing = !typing;
            if typing { video.text_input().start(&display.window) } else { video.text_input().stop(&display.window) }
        }
        let updated = Instant::now();
        let mut drawn = updated;
        if ready {
            app.draw(&mut list, display.size(), elapsed.as_secs_f32());
            drawn = Instant::now();
            display.present(&list);
        } else {
            // Minimised or hidden: nobody sees the frames, so do not burn a core on them.
            std::thread::sleep(Duration::from_millis(5));
        }
        if let Some(seconds) = bench {
            // The first second covers the countdown and the window settling.
            let begin = *measured.get_or_insert(now + Duration::from_secs(1));
            if now >= begin && ready {
                report.frame.push(elapsed);
                report.cpu.push(now.elapsed());
                report.draw.push(drawn - updated);
                report.submit.push(drawn.elapsed());
                report.push_gpu(display.renderer.gpu_time());
            }
            if now >= begin + Duration::from_secs(seconds.into()) {
                break;
            }
        }
    }
    if bench.is_some() {
        let [w, h] = display.size();
        let title = format!("window {w}x{h}, 4 CPU fighters, {:?}, {}", display.present_mode(), adapter(&display));
        return report.conclude(&title, app.shared.timings.as_ref());
    }
    app.shared.store.settings.video.fullscreen |= forced;
    // Nothing is drawn any more, so the caller shows this one.
    app.shared.store.save().map_err(|e| format!("The settings could not be saved: {e}"))
}

fn adapter(display: &Display) -> String {
    display.renderer.adapter().get_info().name
}

/// Plays the whole replay without drawing it.
pub fn verify(replay: &Replay, app: &App) -> String {
    let data = &app.shared.content.game;
    let mut bout = crate::bout::Bout::playback(data, replay.clone());
    while bout.tick(data, |_, _| sim::Input::default()) {}
    match bout.diverged {
        Some(tick) => format!("replay differs from the recording at tick {tick}"),
        None => format!("replay verified: {} ticks, every hash matches", bout.state.tick),
    }
}
