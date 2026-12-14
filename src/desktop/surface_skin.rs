use crate::ui::rig::gpu_skin::{Bind, Pose, STRIDE};
use eframe::glow::{self, HasContext};

pub(super) const UNIT: u32 = 16;

pub(super) struct Buffers {
    pub vao: glow::VertexArray,
    vertices: glow::Buffer,
    indices: glow::Buffer,
    palette: glow::Texture,
    joints: i32,
}

impl Buffers {
    pub unsafe fn new(gl: &glow::Context, bind: &Bind) -> Result<Self, String> {
        let vao = gl.create_vertex_array()?;
        let vertices = gl.create_buffer().map_err(|e| {
            gl.delete_vertex_array(vao);
            e
        })?;
        let indices = gl.create_buffer().map_err(|e| {
            gl.delete_buffer(vertices);
            gl.delete_vertex_array(vao);
            e
        })?;
        let palette = gl.create_texture().map_err(|e| {
            gl.delete_buffer(indices);
            gl.delete_buffer(vertices);
            gl.delete_vertex_array(vao);
            e
        })?;
        let buffers = Self { vao, vertices, indices, palette, joints: bind.joints as i32 };
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vertices));
        let data = std::slice::from_raw_parts(bind.vertices.as_ptr().cast::<u8>(),
            std::mem::size_of_val(bind.vertices.as_slice()));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, data, glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(indices));
        let data = std::slice::from_raw_parts(bind.indices.as_ptr().cast::<u8>(),
            std::mem::size_of_val(bind.indices.as_slice()));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, data, glow::STATIC_DRAW);
        let mut offset = 0;
        for (i, components) in [4,3,4,2,4,4,2,2,4,4,4,4].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, components, glow::FLOAT, false,
                (STRIDE * 4) as i32, offset);
            offset += components * 4;
        }
        debug_assert_eq!(offset, (STRIDE * 4) as i32);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.active_texture(glow::TEXTURE0 + UNIT);
        gl.bind_texture(glow::TEXTURE_2D, Some(palette));
        for name in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, glow::NEAREST as i32);
        }
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA32F as i32, 6, buffers.joints, 0,
            glow::RGBA, glow::FLOAT, glow::PixelUnpackData::Slice(None));
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.active_texture(glow::TEXTURE0);
        let error = gl.get_error();
        if error != glow::NO_ERROR {
            buffers.destroy(gl);
            return Err(format!("OpenGL {error:#x}"));
        }
        Ok(buffers)
    }

    pub unsafe fn bind(&self, gl: &glow::Context, pose: &Pose, changed: bool) {
        gl.active_texture(glow::TEXTURE0 + UNIT);
        gl.bind_sampler(UNIT, None);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.palette));
        if changed {
            debug_assert_eq!(pose.palette.len(), self.joints as usize * 6);
            let data = std::slice::from_raw_parts(pose.palette.as_ptr().cast::<u8>(),
                std::mem::size_of_val(pose.palette.as_slice()));
            gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 6, self.joints, glow::RGBA,
                glow::FLOAT, glow::PixelUnpackData::Slice(Some(data)));
        }
    }

    pub unsafe fn destroy(self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        gl.delete_buffer(self.vertices);
        gl.delete_buffer(self.indices);
        gl.delete_texture(self.palette);
    }
}
