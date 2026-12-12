use sdl2::keyboard::Keycode;
use sdl2::sys::SDL_Event;
use sdl2::sys::SDL_EventType::SDL_KEYDOWN;
use sdl2::sys::SDL_EventType::SDL_QUIT;
use sdl2::sys::SDL_KeyCode::SDLK_ESCAPE;
use sdl2::sys::SDL_KeyCode::SDLK_LALT;
use sdl2::sys::SDL_KeyCode::SDLK_RALT;
use sdl2::sys::SDL_KeyCode::SDLK_SPACE;
use sdl2::sys::SDL_PeepEvents;
use sdl2::sys::SDL_PumpEvents;
use sdl2::sys::SDL_eventaction::SDL_GETEVENT;
use sdl2::sys::SDL_eventaction::SDL_PEEKEVENT;
use std::mem;

#[derive(Debug, Clone, Copy)]
pub enum RawEvent {
    Quit,
    KeyDown(Keycode),
    Other,
}

pub fn poll_raw_events(_event_pump: &mut sdl2::EventPump) -> Vec<RawEvent> {
    let mut events = Vec::new();
    unsafe {
        SDL_PumpEvents();
        let mut sdl_event: SDL_Event = mem::zeroed();
        while SDL_PeepEvents(&mut sdl_event, 1, SDL_PEEKEVENT, 0, u32::MAX) > 0 {
            let event_type = sdl_event.type_ as u32;
            let raw_event = match event_type {
                x if x == SDL_QUIT as u32 => RawEvent::Quit,
                x if x == SDL_KEYDOWN as u32 => {
                    let key_event = sdl_event.key;
                    let keycode = match key_event.keysym.sym {
                        x if x == SDLK_LALT as i32 => Some(Keycode::LAlt),
                        x if x == SDLK_RALT as i32 => Some(Keycode::RAlt),
                        x if x == SDLK_ESCAPE as i32 => Some(Keycode::Escape),
                        x if x == SDLK_SPACE as i32 => Some(Keycode::Space),
                        _ => None,
                    };
                    keycode.map(RawEvent::KeyDown).unwrap_or(RawEvent::Other)
                }
                _ => RawEvent::Other,
            };
            events.push(raw_event);
            // Remove the event from queue
            SDL_PeepEvents(&mut sdl_event, 1, SDL_GETEVENT, 0, u32::MAX);
        }
    }
    events
}
