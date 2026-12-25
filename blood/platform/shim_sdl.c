// Flattens the unions, properties and callbacks of SDL3 for Blood. No decision is taken here.
#include <SDL3/SDL.h>
#include <stdint.h>

SDL_Window *platform_window(const char *title, int width, int height, uint64_t flags) {
    SDL_PropertiesID p = SDL_CreateProperties();
    SDL_SetStringProperty(p, SDL_PROP_WINDOW_CREATE_TITLE_STRING, title);
    SDL_SetNumberProperty(p, SDL_PROP_WINDOW_CREATE_X_NUMBER, SDL_WINDOWPOS_CENTERED);
    SDL_SetNumberProperty(p, SDL_PROP_WINDOW_CREATE_Y_NUMBER, SDL_WINDOWPOS_CENTERED);
    SDL_SetNumberProperty(p, SDL_PROP_WINDOW_CREATE_WIDTH_NUMBER, width);
    SDL_SetNumberProperty(p, SDL_PROP_WINDOW_CREATE_HEIGHT_NUMBER, height);
    SDL_SetNumberProperty(p, SDL_PROP_WINDOW_CREATE_FLAGS_NUMBER, (Sint64)flags);
    SDL_Window *window = SDL_CreateWindowWithProperties(p);
    SDL_DestroyProperties(p);
    return window;
}

typedef struct {
    void *wayland_display, *wayland_surface, *x11_display;
    uint64_t x11_window;
    void *win32_instance, *win32_window, *metal_layer;
} Handles;

#ifdef SDL_PLATFORM_MACOS
#define METAL_VIEW "offscroll.metal_view"

// Metal draws on a view inside the window: made once, then kept with the window.
static void *metal_layer(SDL_Window *window, SDL_PropertiesID p) {
    SDL_MetalView view = SDL_GetPointerProperty(p, METAL_VIEW, NULL);
    if (!view) {
        view = SDL_Metal_CreateView(window);
        SDL_SetPointerProperty(p, METAL_VIEW, view);
    }
    return view ? SDL_Metal_GetLayer(view) : NULL;
}
#endif

void platform_close_window(SDL_Window *window) {
#ifdef SDL_PLATFORM_MACOS
    SDL_MetalView view = SDL_GetPointerProperty(SDL_GetWindowProperties(window), METAL_VIEW, NULL);
    if (view) SDL_Metal_DestroyView(view);
#endif
    SDL_DestroyWindow(window);
}

#ifdef SDL_PLATFORM_LINUX
// The part of wayland-client that tells when a frame was shown. Wayland says nothing while nobody sees the window.
static struct {
    void *(*marshal)(void *proxy, uint32_t request, const void *result, uint32_t version, uint32_t flags, ...);
    int (*listen)(void *proxy, void (**listener)(void), void *data);
    uint32_t (*version)(void *proxy);
    void (*destroy)(void *proxy);
    const void *callback;
} wayland;

enum { WL_SURFACE_FRAME = 3, WL_SURFACE_COMMIT = 6 };

// When the frame that is still to be shown was presented, 0 without one.
static uint64_t presented_at, nudged_at;

static void *wayland_surface(SDL_Window *window) {
    return SDL_GetPointerProperty(SDL_GetWindowProperties(window), SDL_PROP_WINDOW_WAYLAND_SURFACE_POINTER, NULL);
}

static bool load_wayland(void) {
    static bool tried;
    if (tried) return wayland.callback;
    tried = true;
    // SDL has it open already, and keeps it.
    SDL_SharedObject *library = SDL_LoadObject("libwayland-client.so.0");
    if (!library) return false;
    *(SDL_FunctionPointer *)&wayland.marshal = SDL_LoadFunction(library, "wl_proxy_marshal_flags");
    *(SDL_FunctionPointer *)&wayland.listen = SDL_LoadFunction(library, "wl_proxy_add_listener");
    *(SDL_FunctionPointer *)&wayland.version = SDL_LoadFunction(library, "wl_proxy_get_version");
    *(SDL_FunctionPointer *)&wayland.destroy = SDL_LoadFunction(library, "wl_proxy_destroy");
    if (wayland.marshal && wayland.listen && wayland.version && wayland.destroy)
        *(SDL_FunctionPointer *)&wayland.callback = SDL_LoadFunction(library, "wl_callback_interface");
    return wayland.callback;
}

static void frame_shown(void *data, void *callback, uint32_t time) {
    (void)data, (void)time;
    wayland.destroy(callback);
    presented_at = 0;
}
#endif

// Call just before a frame is presented, to learn from `platform_unshown` when it was shown.
void platform_watch_frame(SDL_Window *window) {
#ifdef SDL_PLATFORM_LINUX
    static void (*listener[])(void) = {(void (*)(void))frame_shown};
    void *surface = wayland_surface(window);
    if (!surface || presented_at || !load_wayland()) return;
    void *callback = wayland.marshal(surface, WL_SURFACE_FRAME, wayland.callback, wayland.version(surface), 0, NULL);
    if (!callback) return;
    wayland.listen(callback, listener, NULL);
    presented_at = nudged_at = SDL_GetTicksNS();
#else
    (void)window;
#endif
}

// Nanoseconds for which the watched frame has not been shown, 0 once it was or where the system does not tell. Waits for it
// until that reaches `patience`.
uint64_t platform_unshown(SDL_Window *window, uint64_t patience) {
#ifdef SDL_PLATFORM_LINUX
    while (presented_at) {
        uint64_t now = SDL_GetTicksNS();
        if (now - presented_at >= patience) {
            // A frame that was refused took its watch with it: this sends the watch alone.
            if (now - nudged_at >= SDL_NS_PER_SECOND) {
                nudged_at = now;
                void *surface = wayland_surface(window);
                wayland.marshal(surface, WL_SURFACE_COMMIT, NULL, wayland.version(surface), 0);
            }
            return now - presented_at;
        }
        SDL_DelayNS(500000);
        SDL_PumpEvents();
    }
#else
    (void)window, (void)patience;
#endif
    return 0;
}

// What the window system calls the window. A window has the handles of only one system.
void platform_handles(SDL_Window *window, Handles *out) {
    SDL_PropertiesID p = SDL_GetWindowProperties(window);
    out->wayland_display = SDL_GetPointerProperty(p, SDL_PROP_WINDOW_WAYLAND_DISPLAY_POINTER, NULL);
    out->wayland_surface = SDL_GetPointerProperty(p, SDL_PROP_WINDOW_WAYLAND_SURFACE_POINTER, NULL);
    out->x11_display = SDL_GetPointerProperty(p, SDL_PROP_WINDOW_X11_DISPLAY_POINTER, NULL);
    out->x11_window = (uint64_t)SDL_GetNumberProperty(p, SDL_PROP_WINDOW_X11_WINDOW_NUMBER, 0);
    out->win32_instance = SDL_GetPointerProperty(p, SDL_PROP_WINDOW_WIN32_INSTANCE_POINTER, NULL);
    out->win32_window = SDL_GetPointerProperty(p, SDL_PROP_WINDOW_WIN32_HWND_POINTER, NULL);
#ifdef SDL_PLATFORM_MACOS
    out->metal_layer = metal_layer(window, p);
#endif
}

// Of the display that shows the window now, which can change at any time. 0 when nobody knows.
float platform_refresh_rate(SDL_Window *window) {
    const SDL_DisplayMode *mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(window));
    return mode ? mode->refresh_rate : 0.0f;
}

// Looking for controllers takes a quarter of a second, spent in the drivers. On Linux another thread can do it.
static SDL_Thread *search;
static SDL_AtomicInt search_over;

#ifdef SDL_PLATFORM_LINUX
static int SDLCALL look_for_pads(void *unused) {
    (void)unused;
    if (!SDL_InitSubSystem(SDL_INIT_GAMEPAD)) SDL_Log("no controllers: %s", SDL_GetError());
    SDL_SetAtomicInt(&search_over, 1);
    return 0;
}
#endif

bool platform_start_pads(void) {
#ifdef SDL_PLATFORM_LINUX
    // Reading events updates the controllers, and would wait for the whole search.
    SDL_SetHint(SDL_HINT_AUTO_UPDATE_JOYSTICKS, "0");
    SDL_SetAtomicInt(&search_over, 0);
    search = SDL_CreateThread(look_for_pads, "controllers", NULL);
    if (search) return true;
    SDL_SetHint(SDL_HINT_AUTO_UPDATE_JOYSTICKS, "1");
#endif
    return SDL_InitSubSystem(SDL_INIT_GAMEPAD);
}

// Waits for the controllers that are plugged in.
void platform_finish_pads(void) {
    if (!search) return;
    SDL_WaitThread(search, NULL);
    search = NULL;
    SDL_SetHint(SDL_HINT_AUTO_UPDATE_JOYSTICKS, "1");
}

void platform_quit(void) {
    platform_finish_pads();
    SDL_Quit();
}

// The members of SDL_Event that the game reads. `which` is a controller, `code` a scancode, a button or an axis.
typedef struct {
    uint32_t kind, which, code, mods;
    int32_t value;
    uint32_t down, repeat, text_length;
} Flat;

// Takes the next event, false when there is none. Typed text goes to `text`.
bool platform_poll(Flat *out, uint8_t *text, size_t room) {
    if (search && SDL_GetAtomicInt(&search_over)) platform_finish_pads();
    SDL_Event e;
    if (!SDL_PollEvent(&e)) return false;
    *out = (Flat){.kind = e.type};
    switch (e.type) {
    case SDL_EVENT_KEY_DOWN:
    case SDL_EVENT_KEY_UP:
        out->code = e.key.scancode;
        out->mods = e.key.mod;
        out->down = e.key.down;
        out->repeat = e.key.repeat;
        break;
    case SDL_EVENT_TEXT_INPUT:
        out->text_length = (uint32_t)SDL_utf8strlcpy((char *)text, e.text.text, room);
        break;
    case SDL_EVENT_GAMEPAD_ADDED:
    case SDL_EVENT_GAMEPAD_REMOVED:
        out->which = e.gdevice.which;
        break;
    case SDL_EVENT_GAMEPAD_BUTTON_DOWN:
    case SDL_EVENT_GAMEPAD_BUTTON_UP:
        out->which = e.gbutton.which;
        out->code = e.gbutton.button;
        out->down = e.gbutton.down;
        break;
    case SDL_EVENT_GAMEPAD_AXIS_MOTION:
        out->which = e.gaxis.which;
        out->code = e.gaxis.axis;
        out->value = e.gaxis.value;
        break;
    default:
        break;
    }
    return true;
}

// Identifiers of the playback devices, as many as fit.
uint64_t platform_playback_devices(uint32_t *out, size_t room) {
    int count = 0;
    SDL_AudioDeviceID *devices = SDL_GetAudioPlaybackDevices(&count);
    if (!devices) return 0;
    uint64_t kept = (uint64_t)count < room ? (uint64_t)count : room;
    for (uint64_t i = 0; i < kept; i++) out[i] = devices[i];
    SDL_free(devices);
    return kept;
}

enum { BLOCK = 512 };

typedef struct {
    SDL_AudioStream *stream;
    void (*fill)(uint64_t user, float *out, size_t count);
    uint64_t user;
    float block[BLOCK];
} Playing;

static void SDLCALL pull(void *user, SDL_AudioStream *stream, int needed, int total) {
    (void)total;
    Playing *playing = user;
    // Whole frames of two samples.
    size_t left = needed > 0 ? ((size_t)needed / sizeof(float) + 1) / 2 * 2 : 0;
    while (left > 0) {
        size_t part = left < BLOCK ? left : BLOCK;
        playing->fill(playing->user, playing->block, part);
        // The device is going away: SDL reopens another one or stops calling.
        if (!SDL_PutAudioStreamData(stream, playing->block, (int)(part * sizeof(float)))) return;
        left -= part;
    }
}

// Plays 32-bit floats, two channels. NULL on failure, with the reason in SDL_GetError.
Playing *platform_play(uint32_t device, int rate, void (*fill)(uint64_t, float *, size_t), uint64_t user) {
    Playing *playing = SDL_calloc(1, sizeof(Playing));
    if (!playing) return NULL;
    playing->fill = fill;
    playing->user = user;
    SDL_AudioSpec spec = {.format = SDL_AUDIO_F32, .channels = 2, .freq = rate};
    playing->stream = SDL_OpenAudioDeviceStream(device, &spec, pull, playing);
    if (playing->stream && SDL_ResumeAudioStreamDevice(playing->stream)) return playing;
    SDL_DestroyAudioStream(playing->stream);
    SDL_free(playing);
    return NULL;
}

// Once this returns, `fill` is not running and will not be called again: SDL holds the lock of the stream while it
// calls, and a paused device starts no call.
void platform_stop(Playing *playing) {
    SDL_PauseAudioStreamDevice(playing->stream);
    SDL_LockAudioStream(playing->stream);
    SDL_UnlockAudioStream(playing->stream);
    SDL_DestroyAudioStream(playing->stream);
    SDL_free(playing);
}
