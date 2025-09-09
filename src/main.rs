#![warn(clippy::pedantic, clippy::all, clippy::nursery)]

trait WindowHandler {
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        event: winit::event::WindowEvent,
    ) {
    }
}

struct Menu {
    window: winit::window::Window,
}

impl WindowHandler for Menu {}

struct App {
    windows: std::collections::HashMap<winit::window::WindowId, Box<dyn WindowHandler>>,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl App {
    async fn new() -> Self {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptionsBase::default());

        let (device, queue) = adapter
            .await
            .unwrap()
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .unwrap();

        Self {
            windows: std::collections::HashMap::new(),
            device,
            queue,
        }
    }
}

impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = event_loop
            .create_window(winit::window::WindowAttributes::default())
            .unwrap();

        let id = window.id();
        let window_handler = Box::new(Menu { window });

        self.windows.insert(id, window_handler);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let Some(handler) = self.windows.get_mut(&window_id) {
            handler.window_event(event_loop, event);
        }
    }
}

fn main() {
    smol::block_on(async {
        let event_loop = winit::event_loop::EventLoop::builder().build().unwrap();
        let app = App::new();

        event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
        event_loop.run_app(&mut app.await).unwrap();
    });
}
