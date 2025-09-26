#![warn(clippy::pedantic, clippy::all, clippy::nursery)]

// https://doc.rust-lang.org/beta/std/task/trait.Wake.html
fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    struct ThreadWaker(std::thread::Thread);

    impl std::task::Wake for ThreadWaker {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.unpark();
        }
    }

    let mut fut = std::pin::pin!(future);

    let t = std::thread::current();
    let waker = std::sync::Arc::new(ThreadWaker(t)).into();
    let mut cx = std::task::Context::from_waker(&waker);

    loop {
        match fut.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(res) => return res,
            std::task::Poll::Pending => std::thread::park(),
        }
    }
}

type WindowHandlerInitilizer = Box<
    dyn Fn(
        &winit::event_loop::ActiveEventLoop,
    ) -> (winit::window::WindowId, Box<dyn WindowHandler>),
>;

enum Command {
    Nothing,
    RemoveWindow(winit::window::WindowId),
    AddWindow(WindowHandlerInitilizer),
}

trait WindowHandler {
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        event: winit::event::WindowEvent,
    ) -> Command {
        Command::Nothing
    }
}

struct App {
    windows: std::collections::HashMap<winit::window::WindowId, Box<dyn WindowHandler>>,
    resumed_fn: WindowHandlerInitilizer,
}

impl App {
    fn new(resumed_fn: WindowHandlerInitilizer) -> Self {
        Self {
            windows: std::collections::HashMap::new(),
            resumed_fn,
        }
    }
}

impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let Self {
            windows,
            resumed_fn,
        } = self;

        let (id, window_handler) = (resumed_fn)(event_loop);

        windows.insert(id, window_handler);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let Some(handler) = self.windows.get_mut(&window_id) else {
            return;
        };

        match handler.window_event(event_loop, event) {
            Command::Nothing => {}
            Command::RemoveWindow(window_id) => {
                drop(self.windows.remove(&window_id));
            }
            Command::AddWindow(f) => {
                let (id, window_handler) = (f)(event_loop);

                _ = self.windows.insert(id, window_handler);
            }
        }

        if self.windows.is_empty() {
            event_loop.exit();
        }
    }
}

struct Menu {
    window: std::sync::Arc<winit::window::Window>,
}

impl Menu {
    fn new(window: std::sync::Arc<winit::window::Window>) -> Self {
        let winit::dpi::PhysicalSize { width, height } = window.inner_size();

        Self { window }
    }
}

impl WindowHandler for Menu {
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        event: winit::event::WindowEvent,
    ) -> Command {
        if event == winit::event::WindowEvent::RedrawRequested {}

        if let winit::event::WindowEvent::MouseInput {
            device_id: _,
            state: winit::event::ElementState::Pressed,
            button: winit::event::MouseButton::Left,
        } = event
        {
            return Command::AddWindow(Box::new(|event_loop| {
                let window = std::sync::Arc::new(
                    event_loop
                        .create_window(winit::window::WindowAttributes::default())
                        .unwrap(),
                );

                let id = window.id();
                let window_handler = Box::new(Self::new(window));

                (id, window_handler)
            }));
        }

        if event == winit::event::WindowEvent::CloseRequested {
            return Command::RemoveWindow(self.window.id());
        }

        Command::Nothing
    }
}

fn main() {
    let library = vulkano::VulkanLibrary::new().expect("no local Culkan library/DLL");
    let instance = vulkano::instance::Instance::new(
        library,
        vulkano::instance::InstanceCreateInfo {
            flags: vulkano::instance::InstanceCreateFlags::ENUMERATE_PORTABILITY,
            ..Default::default()
        },
    )
    .expect("failed to create instance");

    let physical_device = instance
        .enumerate_physical_devices()
        .expect("could not enumerate devices")
        .next()
        .expect("no devices available");

    let queue_family_index = physical_device
        .queue_family_properties()
        .iter()
        .enumerate()
        .position(|(_queue_family_index, queue_family_properties)| {
            queue_family_properties
                .queue_flags
                .contains(vulkano::device::QueueFlags::GRAPHICS)
        })
        .expect("couldn't find a graphical queue family") as u32;

    let (device, mut queues) = vulkano::device::Device::new(
        physical_device,
        vulkano::device::DeviceCreateInfo {
            queue_create_infos: vec![vulkano::device::QueueCreateInfo {
                queue_family_index,
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .expect("failed to create device");

    let queue = queues.next().unwrap();

    let event_loop = winit::event_loop::EventLoop::builder().build().unwrap();

    let mut app = App::new(Box::new(|event_loop| {
        let window = std::sync::Arc::new(
            event_loop
                .create_window(winit::window::WindowAttributes::default())
                .unwrap(),
        );

        let id = window.id();
        let window_handler = Box::new(Menu::new(window));

        (id, window_handler)
    }));

    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
    event_loop.run_app(&mut app).unwrap();

    println!("exit");
}
