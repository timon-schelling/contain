use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::rc::Rc;
use std::thread;

use wl_proxy::baseline::Baseline;
use wl_proxy::client::ClientHandler;
use wl_proxy::object::{ConcreteObject, Object, ObjectCoreApi, ObjectRcUtils};
use wl_proxy::protocols::wayland::wl_buffer::{WlBuffer, WlBufferHandler};
use wl_proxy::protocols::wayland::wl_display::{WlDisplay, WlDisplayHandler};
use wl_proxy::protocols::wayland::wl_registry::{WlRegistry, WlRegistryHandler};
use wl_proxy::protocols::wayland::wl_shm::{WlShm, WlShmFormat, WlShmHandler};
use wl_proxy::protocols::wayland::wl_shm_pool::{WlShmPool, WlShmPoolHandler};
use wl_proxy::protocols::wayland::wl_surface::WlSurface;
use wl_proxy::protocols::xdg_shell::xdg_surface::{XdgSurface, XdgSurfaceHandler};
use wl_proxy::protocols::xdg_shell::xdg_toplevel::{XdgToplevel, XdgToplevelHandler};
use wl_proxy::protocols::xdg_shell::xdg_wm_base::{XdgWmBase, XdgWmBaseHandler};
use wl_proxy::state::{Destructor, State, StateError};

#[derive(Clone)]
pub struct Options {
    pub socket: PathBuf,
    pub title_prefix: String,
}

pub fn spawn_proxy(options: Options) -> io::Result<()> {
    let listener = UnixListener::bind(&options.socket)?;

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                continue;
            };
            let options = options.clone();
            thread::spawn(move || {
                if let Err(e) = run_proxy_client(stream, options) {
                    eprintln!("contain: wayland proxy: {}", e);
                }
            });
        }
    });

    Ok(())
}

fn run_proxy_client(stream: UnixStream, options: Options) -> Result<(), StateError> {
    let state = State::builder(Baseline::ALL_OF_THEM).build()?;
    let handler = Client {
        options,
        _destructor: Some(state.create_destructor()),
    };

    let client = state.add_client(&Rc::new(OwnedFd::from(stream)))?;
    client.display().set_handler(handler.clone());
    client.set_handler(handler);

    while state.is_not_destroyed() {
        state.dispatch_blocking()?;
    }

    Ok(())
}

struct Client {
    options: Options,
    _destructor: Option<Destructor>,
}

impl Clone for Client {
    fn clone(&self) -> Self {
        Client {
            options: self.options.clone(),
            _destructor: None,
        }
    }
}

impl ClientHandler for Client {}

impl WlDisplayHandler for Client {
    fn handle_get_registry(&mut self, slf: &Rc<WlDisplay>, registry: &Rc<WlRegistry>) {
        registry.set_handler(self.clone());
        slf.send_get_registry(registry);
    }
}

impl WlRegistryHandler for Client {
    fn handle_bind(&mut self, slf: &Rc<WlRegistry>, name: u32, id: Rc<dyn Object>) {
        match id.interface() {
            XdgWmBase::INTERFACE => {
                id.downcast::<XdgWmBase>().set_handler(self.clone());
            }
            WlShm::INTERFACE => {
                id.downcast::<WlShm>().set_handler(self.clone());
            }
            _ => {}
        }
        slf.send_bind(name, id);
    }
}

impl WlShmHandler for Client {
    fn handle_create_pool(
        &mut self,
        slf: &Rc<WlShm>,
        id: &Rc<WlShmPool>,
        fd: &Rc<OwnedFd>,
        size: i32,
    ) {
        id.set_handler(self.clone());
        slf.send_create_pool(id, fd, size);
    }
}

impl WlShmPoolHandler for Client {
    fn handle_create_buffer(
        &mut self,
        slf: &Rc<WlShmPool>,
        id: &Rc<WlBuffer>,
        offset: i32,
        width: i32,
        height: i32,
        stride: i32,
        format: WlShmFormat,
    ) {
        id.set_handler(self.clone());
        slf.send_create_buffer(id, offset, width, height, stride, format);
    }

    fn handle_destroy(&mut self, slf: &Rc<WlShmPool>) {
        slf.send_destroy();
        slf.delete_id();
    }
}

impl WlBufferHandler for Client {
    fn handle_destroy(&mut self, slf: &Rc<WlBuffer>) {
        slf.send_destroy();
        slf.delete_id();
    }
}

impl XdgWmBaseHandler for Client {
    fn handle_get_xdg_surface(
        &mut self,
        slf: &Rc<XdgWmBase>,
        id: &Rc<XdgSurface>,
        surface: &Rc<WlSurface>,
    ) {
        id.set_handler(self.clone());
        slf.send_get_xdg_surface(id, surface);
    }
}

impl XdgSurfaceHandler for Client {
    fn handle_get_toplevel(&mut self, slf: &Rc<XdgSurface>, id: &Rc<XdgToplevel>) {
        id.set_handler(self.clone());
        slf.send_get_toplevel(id);
        id.send_set_title(&self.options.title_prefix);
    }
}

impl XdgToplevelHandler for Client {
    fn handle_set_title(&mut self, slf: &Rc<XdgToplevel>, title: &str) {
        slf.send_set_title(&format!("{}{}", self.options.title_prefix, title));
    }
}
