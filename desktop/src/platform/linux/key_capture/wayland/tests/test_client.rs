//! A program with windows, and a user at the keyboard.

use std::ffi::c_void;
use std::io::Write;
use std::os::fd::AsFd;
use std::ptr::NonNull;

use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_keyboard;
use wayland_client::protocol::wl_keyboard::{KeyState, KeymapFormat, WlKeyboard};
use wayland_client::protocol::wl_registry;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1, zwp_virtual_keyboard_v1,
};
use zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1;
use zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1;

/// The usual layout, which the compositor looks up in its own files.
const KEYMAP: &str = r#"xkb_keymap {
    xkb_keycodes { include "evdev" };
    xkb_types { include "complete" };
    xkb_compat { include "complete" };
    xkb_symbols { include "pc+us" };
};"#;

/// A connection with an own keyboard, which types into whatever window has the focus.
pub(super) struct TestClient {
    connection: Connection,
    globals: GlobalList,
    queue: EventQueue<Seen>,
    seen: Seen,
    keyboard: ZwpVirtualKeyboardV1,
    /// The modifiers held, as the bits of the layout.
    modifiers: u32,
}

/// A window on the screen.
pub(super) struct TestWindow {
    surface: WlSurface,
    shell_surface: XdgSurface,
    toplevel: XdgToplevel,
}

impl TestWindow {
    pub(super) fn surface(&self) -> NonNull<c_void> {
        NonNull::new(self.surface.id().as_ptr().cast()).unwrap()
    }
}

/// What the compositor has told so far.
#[derive(Default)]
struct Seen {
    /// The window that gets the keys.
    focused: Option<ObjectId>,
    /// The window that may draw.
    configured: Option<ObjectId>,
}

impl TestClient {
    pub(super) fn connect() -> Self {
        let connection = Connection::connect_to_env().unwrap();
        let (globals, mut queue) = registry_queue_init::<Seen>(&connection).unwrap();
        let handle = queue.handle();
        let mut seen = Seen::default();

        let seat: WlSeat = globals.bind(&handle, 1..=5, ()).unwrap();
        let manager: ZwpVirtualKeyboardManagerV1 = globals.bind(&handle, 1..=1, ()).unwrap();
        let keyboard = manager.create_virtual_keyboard(&seat, &handle, ());
        let mut keymap = tempfile::tempfile().unwrap();
        keymap.write_all(KEYMAP.as_bytes()).unwrap();
        keymap.write_all(&[0]).unwrap();
        keyboard.keymap(
            KeymapFormat::XkbV1.into(),
            keymap.as_fd(),
            u32::try_from(KEYMAP.len() + 1).unwrap(),
        );
        queue.roundtrip(&mut seen).unwrap();

        // The seat has a keyboard only now.
        seat.get_keyboard(&handle, ());

        Self {
            connection,
            globals,
            queue,
            seen,
            keyboard,
            modifiers: 0,
        }
    }

    pub(super) fn display(&self) -> NonNull<c_void> {
        NonNull::new(self.connection.backend().display_ptr().cast()).unwrap()
    }

    /// Opens a window and returns once it has the focus, as every new window gets it.
    pub(super) fn open_window(&mut self) -> TestWindow {
        let handle = self.queue.handle();
        let compositor: WlCompositor = self.globals.bind(&handle, 1..=1, ()).unwrap();
        let shell: XdgWmBase = self.globals.bind(&handle, 1..=1, ()).unwrap();
        let memory: WlShm = self.globals.bind(&handle, 1..=1, ()).unwrap();

        let surface = compositor.create_surface(&handle, ());
        let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
        let toplevel = shell_surface.get_toplevel(&handle, ());
        surface.commit();

        while self.seen.configured != Some(shell_surface.id()) {
            self.queue.blocking_dispatch(&mut self.seen).unwrap();
        }

        let pixel = tempfile::tempfile().unwrap();
        pixel.set_len(4).unwrap();
        let pool = memory.create_pool(pixel.as_fd(), 4, &handle, ());
        let buffer = pool.create_buffer(0, 1, 1, 4, Format::Xrgb8888, &handle, ());
        surface.attach(Some(&buffer), 0, 0);
        surface.commit();

        let window = TestWindow {
            surface,
            shell_surface,
            toplevel,
        };
        self.wait_for_focus(&window);

        window
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "the window is gone afterwards"
    )]
    pub(super) fn close_window(&mut self, window: TestWindow) {
        window.toplevel.destroy();
        window.shell_surface.destroy();
        window.surface.destroy();
        self.queue.roundtrip(&mut self.seen).unwrap();
    }

    pub(super) fn wait_for_focus(&mut self, window: &TestWindow) {
        while self.seen.focused != Some(window.surface.id()) {
            self.queue.blocking_dispatch(&mut self.seen).unwrap();
        }
    }

    pub(super) fn tap(&mut self, key: u32) {
        self.press(key);
        self.release(key);
    }

    /// Taps `key` while `modifier` is held.
    pub(super) fn tap_with(&mut self, modifier: u32, key: u32) {
        self.press(modifier);
        self.tap(key);
        self.release(modifier);
    }

    pub(super) fn press(&mut self, key: u32) {
        self.modifiers |= modifier_bit(key);
        self.send(key, KeyState::Pressed);
    }

    pub(super) fn release(&mut self, key: u32) {
        self.modifiers &= !modifier_bit(key);
        self.send(key, KeyState::Released);
    }

    /// Changes one key. The protocol leaves it to the sender to tell the modifiers.
    fn send(&mut self, key: u32, state: KeyState) {
        self.keyboard.key(0, key, state.into());
        self.keyboard.modifiers(self.modifiers, 0, 0, 0);
        self.queue.roundtrip(&mut self.seen).unwrap();
    }
}

/// Returns the bit of a modifier key in the layout, or none for another key.
fn modifier_bit(key: u32) -> u32 {
    match key {
        super::CONTROL => 1 << 2,
        super::SUPER => 1 << 6,
        _ => 0,
    }
}

impl Dispatch<WlKeyboard, ()> for Seen {
    fn event(
        seen: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_keyboard::Event::Enter { surface, .. } => seen.focused = Some(surface.id()),
            wl_keyboard::Event::Leave { .. } => seen.focused = None,
            _ => {}
        }
    }
}

impl Dispatch<XdgSurface, ()> for Seen {
    fn event(
        seen: &mut Self,
        surface: &XdgSurface,
        event: xdg_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
            seen.configured = Some(surface.id());
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Seen {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Seen: ignore WlBuffer);
delegate_noop!(Seen: ignore WlCompositor);
delegate_noop!(Seen: ignore WlSeat);
delegate_noop!(Seen: ignore WlShm);
delegate_noop!(Seen: ignore WlShmPool);
delegate_noop!(Seen: ignore WlSurface);
delegate_noop!(Seen: ignore XdgToplevel);
delegate_noop!(Seen: ignore XdgWmBase);
delegate_noop!(Seen: ignore ZwpVirtualKeyboardManagerV1);
delegate_noop!(Seen: ignore ZwpVirtualKeyboardV1);
