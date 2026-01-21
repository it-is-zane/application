use glfw::Context;

#[warn(clippy::nursery, clippy::pedantic, clippy::all)]

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors!()).unwrap();

    let (mut window, events) = glfw
        .create_window(300, 300, "Hello, World!", glfw::WindowMode::Windowed)
        .unwrap();

    window.make_current();
    window.set_key_polling(true);

    while !window.should_close() {
        window.swap_buffers();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Pos(_, _) => todo!(),
                glfw::WindowEvent::Size(_, _) => todo!(),
                glfw::WindowEvent::Close => todo!(),
                glfw::WindowEvent::Refresh => todo!(),
                glfw::WindowEvent::Focus(_) => todo!(),
                glfw::WindowEvent::Iconify(_) => todo!(),
                glfw::WindowEvent::FramebufferSize(_, _) => todo!(),
                glfw::WindowEvent::MouseButton(mouse_button, action, modifiers) => todo!(),
                glfw::WindowEvent::CursorPos(_, _) => todo!(),
                glfw::WindowEvent::CursorEnter(_) => todo!(),
                glfw::WindowEvent::Scroll(_, _) => todo!(),
                glfw::WindowEvent::Key(key, _, action, modifiers) => todo!(),
                glfw::WindowEvent::Char(_) => todo!(),
                glfw::WindowEvent::CharModifiers(_, modifiers) => todo!(),
                glfw::WindowEvent::FileDrop(path_bufs) => todo!(),
                glfw::WindowEvent::Maximize(_) => todo!(),
                glfw::WindowEvent::ContentScale(_, _) => todo!(),
            }
        }
    }
}
