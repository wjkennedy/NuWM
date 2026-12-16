use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent,
        KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent,
    },
    input::{
        keyboard::{FilterResult, KeysymHandle, keysyms},
        pointer::{
            AxisFrame, ButtonEvent, Focus, GrabStartData as PointerGrabStartData, MotionEvent,
        },
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::SERIAL_COUNTER,
};

use crate::grabs::resize_grab::ResizeEdge;
use crate::grabs::{MoveSurfaceGrab, ResizeSurfaceGrab};
use crate::state::Smallvil;
use smithay::utils::Rectangle;

impl Smallvil {
    pub fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>) {
        self.request_redraw();
        match event {
            InputEvent::Keyboard { event, .. } => {
                // The outer winit window can lose host focus while the nested
                // desktop still has a mapped client. Recover compositor focus
                // before forwarding the physical key event.
                if self.seat.get_keyboard().unwrap().current_focus().is_none() {
                    self.focus_top_window();
                }
                let serial = SERIAL_COUNTER.next_serial();
                let time = Event::time(&event);

                self.seat.get_keyboard().unwrap().input::<(), _>(
                    self,
                    event.key_code(),
                    event.state(),
                    serial,
                    time,
                    |state, modifiers, key| {
                        if event.state() == smithay::backend::input::KeyState::Pressed
                            && modifiers.logo
                            && state.handle_global_key(key, modifiers.shift)
                        {
                            FilterResult::Intercept(())
                        } else {
                            FilterResult::Forward
                        }
                    },
                );
            }
            InputEvent::PointerMotion { .. } => {}
            InputEvent::PointerMotionAbsolute { event, .. } => {
                let output = self.space.outputs().next().unwrap();

                let output_geo = self.space.output_geometry(output).unwrap();

                let pos = event.position_transformed(output_geo.size) + output_geo.loc.to_f64();

                let serial = SERIAL_COUNTER.next_serial();

                let pointer = self.seat.get_pointer().unwrap();

                let under = self.surface_under(pos);

                pointer.motion(
                    self,
                    under,
                    &MotionEvent {
                        location: pos,
                        serial,
                        time: event.time(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerButton { event, .. } => {
                let pointer = self.seat.get_pointer().unwrap();
                let keyboard = self.seat.get_keyboard().unwrap();

                let serial = SERIAL_COUNTER.next_serial();

                let button = event.button_code();

                let button_state = event.state();

                if ButtonState::Pressed == button_state && !pointer.is_grabbed() {
                    if let Some((window, control)) =
                        self.decoration_under(pointer.current_location())
                    {
                        self.space.raise_element(&window, true);
                        let surface = window.toplevel().unwrap().wl_surface().clone();
                        keyboard.set_focus(self, Some(surface), serial);
                        match control {
                            1 => self.minimize_focused(),
                            2 => self.toggle_maximize_focused(),
                            3 => window.toplevel().unwrap().send_close(),
                            _ => {}
                        }
                        self.request_redraw();
                        return;
                    }
                }

                if ButtonState::Pressed == button_state
                    && !pointer.is_grabbed()
                    && pointer.current_location().y < 28.0
                    && pointer.current_location().x < 180.0
                {
                    self.menu_open = !self.menu_open;
                    self.request_redraw();
                    return;
                }

                if ButtonState::Pressed == button_state
                    && !pointer.is_grabbed()
                    && self.seat.get_keyboard().unwrap().modifier_state().logo
                {
                    if let Some((window, _)) = self
                        .space
                        .element_under(pointer.current_location())
                        .map(|(w, l)| (w.clone(), l))
                    {
                        let start_data =
                            pointer.grab_start_data().unwrap_or(PointerGrabStartData {
                                focus: None,
                                button: button,
                                location: pointer.current_location(),
                            });
                        let initial = self.space.element_location(&window).unwrap();
                        if button == 0x110 {
                            pointer.set_grab(
                                self,
                                MoveSurfaceGrab {
                                    start_data,
                                    window,
                                    initial_window_location: initial,
                                },
                                serial,
                                Focus::Clear,
                            );
                            return;
                        } else if button == 0x111 {
                            let rect = Rectangle::new(initial, window.geometry().size);
                            let grab = ResizeSurfaceGrab::start(
                                start_data,
                                window,
                                ResizeEdge::BOTTOM_RIGHT,
                                rect,
                            );
                            pointer.set_grab(self, grab, serial, Focus::Clear);
                            return;
                        }
                    }
                }

                if ButtonState::Pressed == button_state && !pointer.is_grabbed() {
                    if let Some((window, _loc)) = self
                        .space
                        .element_under(pointer.current_location())
                        .map(|(w, l)| (w.clone(), l))
                    {
                        self.space.raise_element(&window, true);
                        keyboard.set_focus(
                            self,
                            Some(window.toplevel().unwrap().wl_surface().clone()),
                            serial,
                        );
                        self.space.elements().for_each(|window| {
                            window.toplevel().unwrap().send_pending_configure();
                        });
                    } else {
                        self.space.elements().for_each(|window| {
                            window.set_activated(false);
                            window.toplevel().unwrap().send_pending_configure();
                        });
                        keyboard.set_focus(self, Option::<WlSurface>::None, serial);
                    }
                };

                pointer.button(
                    self,
                    &ButtonEvent {
                        button,
                        state: button_state,
                        serial,
                        time: event.time(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerAxis { event, .. } => {
                let source = event.source();

                let horizontal_amount = event.amount(Axis::Horizontal).unwrap_or_else(|| {
                    event.amount_v120(Axis::Horizontal).unwrap_or(0.0) * 15.0 / 120.
                });
                let vertical_amount = event.amount(Axis::Vertical).unwrap_or_else(|| {
                    event.amount_v120(Axis::Vertical).unwrap_or(0.0) * 15.0 / 120.
                });
                let horizontal_amount_discrete = event.amount_v120(Axis::Horizontal);
                let vertical_amount_discrete = event.amount_v120(Axis::Vertical);

                let mut frame = AxisFrame::new(event.time()).source(source);
                if horizontal_amount != 0.0 {
                    frame = frame.value(Axis::Horizontal, horizontal_amount);
                    if let Some(discrete) = horizontal_amount_discrete {
                        frame = frame.v120(Axis::Horizontal, discrete as i32);
                    }
                }
                if vertical_amount != 0.0 {
                    frame = frame.value(Axis::Vertical, vertical_amount);
                    if let Some(discrete) = vertical_amount_discrete {
                        frame = frame.v120(Axis::Vertical, discrete as i32);
                    }
                }

                if source == AxisSource::Finger {
                    if event.amount(Axis::Horizontal) == Some(0.0) {
                        frame = frame.stop(Axis::Horizontal);
                    }
                    if event.amount(Axis::Vertical) == Some(0.0) {
                        frame = frame.stop(Axis::Vertical);
                    }
                }

                let pointer = self.seat.get_pointer().unwrap();
                pointer.axis(self, frame);
                pointer.frame(self);
            }
            _ => {}
        }
    }
}

impl Smallvil {
    fn handle_global_key(&mut self, key: KeysymHandle<'_>, shift: bool) -> bool {
        let sym = key.modified_sym();
        match sym.raw() {
            keysyms::KEY_Left if !shift => {
                self.switch_workspace(self.active_workspace.saturating_sub(1))
            }
            keysyms::KEY_Right if !shift => {
                self.switch_workspace((self.active_workspace + 1) % self.workspaces.len())
            }
            keysyms::KEY_1..=keysyms::KEY_4 if shift => {
                self.move_focused_to_workspace((sym.raw() - keysyms::KEY_1) as usize)
            }
            keysyms::KEY_1..=keysyms::KEY_4 => {
                self.switch_workspace((sym.raw() - keysyms::KEY_1) as usize)
            }
            keysyms::KEY_Q => {
                if let Some(window) = self.focused_window() {
                    window.toplevel().unwrap().send_close();
                }
            }
            keysyms::KEY_space => self.menu_open = !self.menu_open,
            keysyms::KEY_M => self.toggle_maximize_focused(),
            keysyms::KEY_N => self.minimize_focused(),
            keysyms::KEY_R => self.restore_minimized(),
            _ => return false,
        }
        true
    }
}
