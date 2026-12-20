use glfw::{Action, Context, Key};
use std::ffi::{c_void, CString};
use std::fs;
use std::ptr;

struct Frame {
    scale: f32,
}

fn compile_shader(source: &str, shader_type: u32) -> u32 {
    unsafe {
        let shader = gl::CreateShader(shader_type);

        let source = CString::new(source).unwrap();

        gl::ShaderSource(
            shader,
            1,
            &source.as_ptr(),
            ptr::null(),
        );

        gl::CompileShader(shader);

        let mut success = 0;
        gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);

        if success == 0 {
            let mut log = vec![0u8; 512];

            gl::GetShaderInfoLog(
                shader,
                512,
                ptr::null_mut(),
                log.as_mut_ptr() as *mut i8,
            );

            panic!(
                "Shader compilation failed:\n{}",
                String::from_utf8_lossy(&log)
            );
        }

        shader
    }
}

fn create_program(vs: &str, fs: &str) -> u32 {
    unsafe {
        let vertex = compile_shader(vs, gl::VERTEX_SHADER);
        let fragment = compile_shader(fs, gl::FRAGMENT_SHADER);

        let program = gl::CreateProgram();

        gl::AttachShader(program, vertex);
        gl::AttachShader(program, fragment);

        gl::LinkProgram(program);

        let mut success = 0;

        gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);

        if success == 0 {
            let mut log = vec![0u8; 512];

            gl::GetProgramInfoLog(
                program,
                512,
                ptr::null_mut(),
                log.as_mut_ptr() as *mut i8,
            );

            panic!(
                "Program linking failed:\n{}",
                String::from_utf8_lossy(&log)
            );
        }

        gl::DeleteShader(vertex);
        gl::DeleteShader(fragment);

        program
    }
}

fn create_mesh() -> (u32, u32) {
    unsafe {
        // position (3 floats) + color (3 floats)
        let vertices: [f32; 18] = [
            -0.8, -0.8, 0.0,  1.0, 0.0, 0.0,
             0.8, -0.8, 0.0,  0.0, 1.0, 0.0,
             0.0,  0.8, 0.0,  0.0, 0.0, 1.0,
        ];

        let indices: [u32; 3] = [0, 1, 2];

        let mut vao = 0;
        let mut vbo = 0;
        let mut ebo = 0;

        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);
        gl::GenBuffers(1, &mut ebo);

        gl::BindVertexArray(vao);

        // vertex buffer
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);

        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * std::mem::size_of::<f32>()) as isize,
            vertices.as_ptr() as *const c_void,
            gl::STATIC_DRAW,
        );

        // index buffer
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo);

        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            (indices.len() * std::mem::size_of::<u32>()) as isize,
            indices.as_ptr() as *const c_void,
            gl::STATIC_DRAW,
        );

        let stride = (6 * std::mem::size_of::<f32>()) as i32;

        // position attribute
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            stride,
            ptr::null(),
        );

        gl::EnableVertexAttribArray(0);

        // color attribute
        gl::VertexAttribPointer(
            1,
            3,
            gl::FLOAT,
            gl::FALSE,
            stride,
            (3 * std::mem::size_of::<f32>()) as *const c_void,
        );

        gl::EnableVertexAttribArray(1);

        gl::BindVertexArray(0);

        (vao, ebo)
    }
}

fn main() {
    // window setup
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(
        glfw::WindowHint::OpenGlProfile(
            glfw::OpenGlProfileHint::Core,
        ),
    );

    let (mut window, events) = glfw
        .create_window(
            480,
            360,
            "m1 triangle",
            glfw::WindowMode::Windowed,
        )
        .expect("Failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);

    // load opengl functions
    gl::load_with(|symbol| {
        window.get_proc_address(symbol)
    });

    // load glsl files
    let vs = fs::read_to_string("../vs_fs/vs.glsl")
        .expect("Failed to read vertex shader");

    let fragment_source = fs::read_to_string("../vs_fs/fs.glsl")
        .expect("Failed to read fragment shader");

    // create shader program
    let shader = create_program(&vs, &fragment_source);

    // create triangle mesh
    let (vao, _ebo) = create_mesh();

    let frame = Frame {
        scale: 1.0,
    };

    // get scale uniform location
    let scale_name = CString::new("scale").unwrap();

    let scale_location = unsafe {
        gl::GetUniformLocation(
            shader,
            scale_name.as_ptr(),
        )
    };

    // main render loop
    while !window.should_close() {
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(
                    Key::Escape,
                    _,
                    Action::Press,
                    _,
                ) => {
                    window.set_should_close(true);
                }
                _ => {}
            }
        }

        unsafe {
            // clear screen
            gl::ClearColor(
                0.05,
                0.05,
                0.08,
                1.0,
            );

            gl::Clear(gl::COLOR_BUFFER_BIT);

            // draw
            gl::UseProgram(shader);

            gl::Uniform1f(
                scale_location,
                frame.scale,
            );

            gl::BindVertexArray(vao);

            gl::DrawElements(
                gl::TRIANGLES,
                3,
                gl::UNSIGNED_INT,
                ptr::null(),
            );

            gl::BindVertexArray(0);
        }

        window.swap_buffers();
    }

    // cleanup everything
    unsafe {
        gl::DeleteVertexArrays(1, &vao);
        gl::DeleteProgram(shader);
    }

    println!("bye!");
}
