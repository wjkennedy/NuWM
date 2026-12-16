use std::{ffi::OsString, sync::Arc};

use smithay::{
    desktop::{PopupManager, Space, Window, WindowSurfaceType},
    input::{Seat, SeatState},
    reexports::{
        calloop::{EventLoop, Interest, LoopSignal, Mode, PostAction, generic::Generic},
        wayland_server::{
            Display, DisplayHandle,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{CompositorClientState, CompositorState},
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        shell::xdg::XdgShellState,
        shm::ShmState,
        socket::ListeningSocketSource,
    },
};

pub struct Smallvil {
    pub start_time: std::time::Instant,
    pub socket_name: OsString,
    pub display_handle: DisplayHandle,

    pub space: Space<Window>,
    pub loop_signal: LoopSignal,

    // Smithay State
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub shm_state: ShmState,
    pub output_manager_state: OutputManagerState,
    pub seat_state: SeatState<Smallvil>,
    pub data_device_state: DataDeviceState,
    pub popups: PopupManager,

    pub seat: Seat<Self>,
    pub scene: crate::scene::Scene,
    pub needs_redraw: bool,
    pub menu_open: bool,

    /// Windows not currently visible on the active desktop. The active desktop is
    /// represented by `space`; keeping inactive windows out of the space means they
    /// are omitted from rendering and input automatically.
    pub workspaces: Vec<Vec<(Window, Point<i32, Logical>)>>,
    pub active_workspace: usize,
    pub minimized: Vec<(Window, Point<i32, Logical>)>,
    pub maximized: Option<(WlSurface, Rectangle<i32, Logical>)>,
}

impl Smallvil {
    pub fn new(event_loop: &mut EventLoop<Self>, display: Display<Self>) -> Self {
        let start_time = std::time::Instant::now();

        let dh = display.handle();

        // Here we initialize implementations of some wayland protocols
        // Some of them require us to implement traits on the Smallvil state,
        // you can find those implementations in the `crate::handlers` module

        // Initialize protocols needed for displaying windows
        let compositor_state = CompositorState::new::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new::<Self>(&dh);
        let shm_state = ShmState::new::<Self>(&dh, vec![]);
        let popups = PopupManager::default();

        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&dh);

        // Data device is responsible for clipboard and drag-and-drop
        let data_device_state = DataDeviceState::new::<Self>(&dh);

        // A seat is a group of keyboards, pointer and touch devices.
        // A seat typically has a pointer and maintains a keyboard focus and a pointer focus.
        let mut seat_state = SeatState::new();
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "winit");

        // Notify clients that we have a keyboard, for the sake of the example we assume that keyboard is always present.
        // You may want to track keyboard hot-plug in real compositor.
        seat.add_keyboard(Default::default(), 200, 25).unwrap();

        // Notify clients that we have a pointer (mouse)
        // Here we assume that there is always pointer plugged in
        seat.add_pointer();

        // A space represents a two-dimensional plane. Windows and Outputs can be mapped onto it.
        //
        // Windows get a position and stacking order through mapping.
        // Outputs become views of a part of the Space and can be rendered via Space::render_output.
        let space = Space::default();

        // Setup a wayland socket that will be used to accept clients
        let socket_name = Self::init_wayland_listener(display, event_loop);

        // Get the loop signal, used to stop the event loop
        let loop_signal = event_loop.get_signal();

        Self {
            start_time,
            display_handle: dh,

            space,
            loop_signal,
            socket_name,

            compositor_state,
            xdg_shell_state,
            shm_state,
            output_manager_state,
            seat_state,
            data_device_state,
            popups,
            seat,
            scene: crate::scene::Scene::new(),
            needs_redraw: true,
            menu_open: false,
            workspaces: (0..4).map(|_| Vec::new()).collect(),
            active_workspace: 0,
            minimized: Vec::new(),
            maximized: None,
        }
    }

    fn init_wayland_listener(
        display: Display<Smallvil>,
        event_loop: &mut EventLoop<Self>,
    ) -> OsString {
        // Creates a new listening socket, automatically choosing the next available `wayland` socket name.
        let listening_socket = ListeningSocketSource::new_auto().unwrap();

        // Get the name of the listening socket.
        // Clients will connect to this socket.
        let socket_name = listening_socket.socket_name().to_os_string();

        let loop_handle = event_loop.handle();

        loop_handle
            .insert_source(listening_socket, move |client_stream, _, state| {
                // Inside the callback, you should insert the client into the display.
                //
                // You may also associate some data with the client when inserting the client.
                state
                    .display_handle
                    .insert_client(client_stream, Arc::new(ClientState::default()))
                    .unwrap();
            })
            .expect("Failed to init the wayland event source.");

        // You also need to add the display itself to the event loop, so that client events will be processed by wayland-server.
        loop_handle
            .insert_source(
                Generic::new(display, Interest::READ, Mode::Level),
                |_, display, state| {
                    // Safety: we don't drop the display
                    unsafe {
                        display.get_mut().dispatch_clients(state).unwrap();
                    }
                    Ok(PostAction::Continue)
                },
            )
            .unwrap();

        socket_name
    }

    pub fn surface_under(
        &self,
        pos: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.space
            .element_under(pos)
            .and_then(|(window, location)| {
                window
                    .surface_under(pos - location.to_f64(), WindowSurfaceType::ALL)
                    .map(|(s, p)| (s, (p + location).to_f64()))
            })
    }

    pub fn request_redraw(&mut self) {
        self.needs_redraw = true;
    }

    pub fn focused_window(&self) -> Option<Window> {
        let surface = self.seat.get_keyboard()?.current_focus()?;
        self.space
            .elements()
            .find(|window| {
                window
                    .toplevel()
                    .map(|t| t.wl_surface() == &surface)
                    .unwrap_or(false)
            })
            .cloned()
    }

    pub fn focus_top_window(&mut self) {
        let window = self.space.elements().next_back().cloned();
        if let Some(window) = window {
            let surface = window.toplevel().unwrap().wl_surface().clone();
            self.seat.get_keyboard().unwrap().set_focus(
                self,
                Some(surface),
                smithay::utils::SERIAL_COUNTER.next_serial(),
            );
        }
    }

    /// Returns a window and vector titlebar control under the pointer.
    /// 0 = titlebar, 1 = minimize, 2 = maximize, 3 = close.
    pub fn decoration_under(&self, pos: Point<f64, Logical>) -> Option<(Window, u8)> {
        self.space.elements().rev().find_map(|window| {
            let location = self.space.element_location(window)?.to_f64();
            let size = window.geometry().size;
            let titlebar = Rectangle::new(
                Point::from((location.x, location.y - 26.0)),
                Size::from((size.w.max(160) as f64, 24.0)),
            );
            if !titlebar.to_f64().contains(pos) {
                return None;
            }
            let right = titlebar.loc.x + titlebar.size.w;
            let control = if pos.x >= right - 30.0 {
                3
            } else if pos.x >= right - 50.0 {
                2
            } else if pos.x >= right - 70.0 {
                1
            } else {
                0
            };
            Some((window.clone(), control))
        })
    }

    pub fn switch_workspace(&mut self, target: usize) {
        if target >= self.workspaces.len() || target == self.active_workspace {
            return;
        }

        let current = self.active_workspace;
        let visible: Vec<_> = self.space.elements().cloned().collect();
        for window in visible {
            if let Some(location) = self.space.element_location(&window) {
                self.space.unmap_elem(&window);
                self.workspaces[current].push((window, location));
            }
        }

        let incoming = std::mem::take(&mut self.workspaces[target]);
        for (window, location) in incoming {
            self.space.map_element(window, location, false);
        }
        self.active_workspace = target;
        self.seat.get_keyboard().unwrap().set_focus(
            self,
            None,
            smithay::utils::SERIAL_COUNTER.next_serial(),
        );
    }

    pub fn move_focused_to_workspace(&mut self, target: usize) {
        if target >= self.workspaces.len() || target == self.active_workspace {
            return;
        }
        let Some(window) = self.focused_window() else {
            return;
        };
        let Some(location) = self.space.element_location(&window) else {
            return;
        };
        self.space.unmap_elem(&window);
        self.workspaces[target].push((window, location));
        self.seat.get_keyboard().unwrap().set_focus(
            self,
            None,
            smithay::utils::SERIAL_COUNTER.next_serial(),
        );
    }

    pub fn minimize_focused(&mut self) {
        if let Some(window) = self.focused_window() {
            if let Some(location) = self.space.element_location(&window) {
                self.space.unmap_elem(&window);
                self.minimized.push((window, location));
                self.seat.get_keyboard().unwrap().set_focus(
                    self,
                    None,
                    smithay::utils::SERIAL_COUNTER.next_serial(),
                );
            }
        }
    }

    pub fn restore_minimized(&mut self) {
        if let Some((window, location)) = self.minimized.pop() {
            let surface = window.toplevel().unwrap().wl_surface().clone();
            self.space.map_element(window, location, true);
            self.seat.get_keyboard().unwrap().set_focus(
                self,
                Some(surface),
                smithay::utils::SERIAL_COUNTER.next_serial(),
            );
        }
    }

    pub fn toggle_maximize_focused(&mut self) {
        let Some(window) = self.focused_window() else {
            return;
        };
        let surface = window.toplevel().unwrap().wl_surface().clone();

        if let Some((old_surface, old_rect)) = self.maximized.take() {
            if old_surface == surface {
                window.toplevel().unwrap().with_pending_state(|state| {
                    state.states.unset(smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Maximized);
                    state.size = Some(old_rect.size);
                });
                self.space.map_element(window.clone(), old_rect.loc, true);
                window.toplevel().unwrap().send_pending_configure();
                return;
            }
            self.maximized = Some((old_surface, old_rect));
        }

        let Some(output) = self.space.outputs().next() else {
            return;
        };
        let Some(output_rect) = self.space.output_geometry(output) else {
            return;
        };
        let Some(old_location) = self.space.element_location(&window) else {
            return;
        };
        let old_rect = Rectangle::new(old_location, window.geometry().size);
        window.toplevel().unwrap().with_pending_state(|state| {
            state.states.set(smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Maximized);
            state.size = Some(output_rect.size);
        });
        self.space
            .map_element(window.clone(), output_rect.loc, true);
        window.toplevel().unwrap().send_pending_configure();
        self.maximized = Some((surface, old_rect));
    }
}

/// Data associated with a wayland client that connects to Smallvil.
/// One instance of this type per client.
#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}
