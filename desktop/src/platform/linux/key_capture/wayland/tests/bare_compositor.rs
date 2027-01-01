//! A compositor that only says what it offers.

use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::ptr::NonNull;
use std::thread;

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_registry;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};

const DISPLAY: u32 = 1;

/// A window on a compositor that answers nothing but the questions which every client starts with.
pub(super) struct BareCompositor {
    connection: Connection,
    surface: WlSurface,
}

impl BareCompositor {
    /// Starts it with these globals. It ends together with the connection.
    pub(super) fn start(globals: &'static [&'static str]) -> Self {
        let (server, client) = UnixStream::pair().unwrap();
        thread::spawn(move || serve(server, globals));

        let connection = Connection::from_socket(client).unwrap();
        let (globals, queue) = registry_queue_init::<Ignored>(&connection).unwrap();
        let compositor: WlCompositor = globals.bind(&queue.handle(), 1..=1, ()).unwrap();
        let surface = compositor.create_surface(&queue.handle(), ());

        Self {
            connection,
            surface,
        }
    }

    pub(super) fn display(&self) -> NonNull<c_void> {
        NonNull::new(self.connection.backend().display_ptr().cast()).unwrap()
    }

    pub(super) fn surface(&self) -> NonNull<c_void> {
        NonNull::new(self.surface.id().as_ptr().cast()).unwrap()
    }
}

/// Answers the requests of one client until it disconnects.
fn serve(mut socket: UnixStream, globals: &[&str]) {
    let mut header = [0; 8];

    while socket.read_exact(&mut header).is_ok() {
        let object = word(&header, 0);
        // The size of the message, header included, stands above the number of the request.
        let (size, request) = (word(&header, 4) >> 16, word(&header, 4) & 0xffff);
        let mut arguments = vec![0; usize::try_from(size).unwrap() - header.len()];
        socket.read_exact(&mut arguments).unwrap();

        match (object, request) {
            // wl_display.sync is answered with wl_callback.done and wl_display.delete_id.
            (DISPLAY, 0) => {
                let callback = word(&arguments, 0);
                send(&mut socket, callback, 0, &[0]);
                send(&mut socket, DISPLAY, 1, &[callback]);
            }
            // wl_display.get_registry is answered with one wl_registry.global for each.
            (DISPLAY, 1) => {
                let registry = word(&arguments, 0);

                for (name, interface) in (1..).zip(globals) {
                    send(&mut socket, registry, 0, &global(name, interface));
                }
            }
            _ => {}
        }
    }
}

/// Returns the arguments of wl_registry.global: a number, a text with its length, a version.
fn global(name: u32, interface: &str) -> Vec<u32> {
    let mut text = interface.as_bytes().to_vec();
    text.push(0);
    let length = u32::try_from(text.len()).unwrap();
    text.resize(text.len().next_multiple_of(4), 0);

    let mut arguments = vec![name, length];
    arguments.extend(text.chunks(4).map(|bytes| word(bytes, 0)));
    arguments.push(5);

    arguments
}

fn send(socket: &mut UnixStream, object: u32, event: u32, arguments: &[u32]) {
    let size = u32::try_from(8 + 4 * arguments.len()).unwrap();
    let message: Vec<u8> = [object, size << 16 | event]
        .iter()
        .chain(arguments)
        .flat_map(|word| word.to_ne_bytes())
        .collect();

    // This fails only when the client has left.
    let _ = socket.write_all(&message);
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

/// The state of a client that needs no events.
struct Ignored;

impl Dispatch<WlRegistry, GlobalListContents> for Ignored {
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

delegate_noop!(Ignored: ignore WlCompositor);
delegate_noop!(Ignored: ignore WlSurface);
