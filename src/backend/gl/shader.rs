//! Shader compilation helpers. SparkGlass does not own the GL context here —
//! the host (an example sandbox today, a platform adapter eventually) creates
//! it and hands us a current `glow::Context` per the FROZEN context-ownership
//! rule.

use glow::HasContext;

/// Compiles and links a vertex/fragment pair. The fragment sources are the
/// same `glass.frag` / `glass_mask.frag` / `blur.frag` files the Macroquad
/// renderer uses — only the vertex stage differs, because it is pipeline
/// plumbing, not material behavior.
pub unsafe fn compile_program(
    gl: &glow::Context,
    vertex_src: &str,
    fragment_src: &str,
) -> Result<glow::NativeProgram, String> {
    unsafe {
        let vertex = compile_stage(gl, glow::VERTEX_SHADER, vertex_src)?;
        let fragment = compile_stage(gl, glow::FRAGMENT_SHADER, fragment_src)?;

        let program = gl.create_program().map_err(|e| format!("create_program: {e}"))?;
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);

        gl.delete_shader(vertex);
        gl.delete_shader(fragment);

        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("program link failed: {log}"));
        }
        Ok(program)
    }
}

unsafe fn compile_stage(
    gl: &glow::Context,
    stage: u32,
    src: &str,
) -> Result<glow::NativeShader, String> {
    unsafe {
        let shader = gl.create_shader(stage).map_err(|e| format!("create_shader: {e}"))?;
        gl.shader_source(shader, &source_for_context(gl, stage, src));
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            return Err(format!("shader compile failed: {log}"));
        }
        Ok(shader)
    }
}

/// The shaders are written in GLSL ES 1.00, which a GLES context takes as-is.
/// Desktop OpenGL Core contexts (such as GDK's default on most Linux desktops)
/// only accept desktop GLSL, so on non-embedded contexts we restate the same
/// source as GLSL 1.50: `attribute`/`varying` become `in`/`out`, `texture2D`
/// becomes `texture`, and `gl_FragColor` becomes a declared output. Material
/// math and uniforms remain untouched.
fn source_for_context<'a>(
    gl: &glow::Context,
    stage: u32,
    src: &'a str,
) -> std::borrow::Cow<'a, str> {
    if gl.version().is_embedded {
        return std::borrow::Cow::Borrowed(src);
    }
    std::borrow::Cow::Owned(desktop_glsl(stage == glow::VERTEX_SHADER, src))
}

/// Restates GLSL ES 1.00 source as desktop GLSL 1.50; see [`source_for_context`].
pub(crate) fn desktop_glsl(vertex: bool, src: &str) -> String {
    let body: String = src
        .lines()
        .filter(|line| !line.trim_start().starts_with("#version"))
        .map(|line| format!("{line}\n"))
        .collect();
    let body = replace_word(&body, "texture2D", "texture");
    let body = replace_word(&body, "gl_FragColor", "spark_glass_frag_color");
    let body = if vertex {
        replace_word(&replace_word(&body, "attribute", "in"), "varying", "out")
    } else {
        replace_word(&body, "varying", "in")
    };
    let prelude = if vertex {
        "#version 150\n"
    } else {
        "#version 150\nout vec4 spark_glass_frag_color;\n"
    };
    format!("{prelude}{body}")
}

/// Replaces `word` only where it stands as a whole identifier.
fn replace_word(text: &str, word: &str, with: &str) -> String {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + word.len()..].chars().next();
        out.push_str(&rest[..at]);
        if before.is_some_and(is_ident) || after.is_some_and(is_ident) {
            out.push_str(word);
        } else {
            out.push_str(with);
        }
        rest = &rest[at + word.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::desktop_glsl;

    fn has_standalone_word(haystack: &str, word: &str) -> bool {
        let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut rest = haystack;
        while let Some(at) = rest.find(word) {
            let before = rest[..at].chars().next_back();
            let after = rest[at + word.len()..].chars().next();
            if !before.is_some_and(is_ident) && !after.is_some_and(is_ident) {
                return true;
            }
            rest = &rest[at + word.len()..];
        }
        false
    }

    #[test]
    fn restates_fragment_shader_for_desktop_gl() {
        let out = desktop_glsl(
            false,
            "#version 100\nprecision highp float;\nvarying vec2 v_uv;\nuniform sampler2D Texture;\n\
             void main() { gl_FragColor = texture2D(Texture, v_uv); }\n",
        );
        assert!(out.starts_with("#version 150\nout vec4 spark_glass_frag_color;\n"));
        assert!(out.contains("in vec2 v_uv;"));
        assert!(out.contains("spark_glass_frag_color = texture(Texture, v_uv);"));
        assert!(!out.contains("#version 100"));
    }

    #[test]
    fn restates_vertex_shader_for_desktop_gl() {
        let out = desktop_glsl(
            true,
            "#version 100\nattribute vec2 a_uv;\nvarying vec2 v_uv;\n",
        );
        assert!(out.starts_with("#version 150\n"));
        assert!(out.contains("in vec2 a_uv;"));
        assert!(out.contains("out vec2 v_uv;"));
        assert!(!out.contains("#version 100"));
    }

    #[test]
    fn replace_word_respects_identifier_boundaries() {
        let src = "#version 100\n\
            float my_texture2D_helper = 1.0;\n\
            float gl_FragColor2 = 0.0;\n\
            float attribute_foo = 0.0;\n\
            float varying_bar = 0.0;\n";
        let out = desktop_glsl(true, src);
        assert!(out.contains("my_texture2D_helper"));
        assert!(out.contains("gl_FragColor2"));
        assert!(out.contains("attribute_foo"));
        assert!(out.contains("varying_bar"));
    }

    #[test]
    fn restates_all_embedded_fragment_shaders_cleanly() {
        for src in [
            include_str!("../../glass.frag"),
            include_str!("../../glass_mask.frag"),
            include_str!("../../blur.frag"),
        ] {
            let out = desktop_glsl(false, src);
            assert!(out.starts_with("#version 150\nout vec4 spark_glass_frag_color;\n"));
            assert!(!out.contains("#version 100"));
            assert!(!has_standalone_word(&out, "texture2D"));
            assert!(!has_standalone_word(&out, "gl_FragColor"));
            assert!(!has_standalone_word(&out, "varying"));
        }
    }
}
