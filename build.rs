//! Compiles the Direct3D 11 renderer's shaders (feature `d3d11`, Windows only),
//! so a host never loads the shader compiler. Does nothing for every other build.
//!
//! The material is `src/glass.frag` and `src/blur.frag`, the wgpu renderer's
//! own sources: they are restated in HLSL here, word for word, and pasted into
//! the shaders in `src/d3d11`. A test there compares the two renderers.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let for_windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    if std::env::var_os("CARGO_FEATURE_D3D11").is_none() || !for_windows {
        return;
    }
    #[cfg(all(windows, feature = "d3d11"))]
    d3d11::compile_shaders();
    #[cfg(not(all(windows, feature = "d3d11")))]
    panic!("the `d3d11` feature needs the Direct3D shader compiler: build it on Windows");
}

#[cfg(all(windows, feature = "d3d11"))]
mod d3d11 {
    use std::ffi::CString;
    use std::path::Path;

    use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
    use windows::core::PCSTR;

    const LENS: &str = "src/d3d11/lens.hlsl";
    const BLUR: &str = "src/d3d11/blur.hlsl";

    pub fn compile_shaders() {
        for file in [LENS, BLUR, "src/glass.frag", "src/blur.frag"] {
            println!("cargo:rerun-if-changed={file}");
        }
        let glass = read(LENS).replace("//@ glass.frag", &melting_shapes(&hlsl("glass.frag")));
        let blur = read(BLUR).replace("//@ blur.frag", &hlsl("blur.frag"));
        let out = std::env::var("OUT_DIR").expect("OUT_DIR");
        for (source, entry, target) in [
            (&glass, "vs", "vs_5_0"),
            (&glass, "ps_glass", "ps_5_0"),
            (&blur, "ps_blur", "ps_5_0"),
        ] {
            let path = Path::new(&out).join(format!("{entry}.hlsl"));
            std::fs::write(&path, source).expect("write source");
            let code = compile(source, entry, target)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            std::fs::write(path.with_extension("cso"), code).expect("write shader");
        }
    }

    fn read(path: &str) -> String {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// A SparkGlass shader in HLSL. Only the spelling changes: every formula and
    /// constant stays as it is.
    fn hlsl(file: &str) -> String {
        let source: String = read(&format!("src/{file}"))
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .map(|line| format!("{line}\n"))
            .collect();
        // The D3D11 renderer binds its own inputs and fills in the parameters itself.
        let (header, body) = source.split_once("};").expect("Params block");
        let (_, params) = header.split_once("uniform Params {").expect("Params block");
        let mut s: String = params
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| format!("static {}\n", line.trim()))
            .collect();
        for line in body.lines() {
            if !line.starts_with("layout(") {
                s += line;
            } else if let Some((_, input)) = line.split_once(" in ") {
                s += &format!("static {input}");
            }
            s += "\n";
        }
        for (glsl, hlsl) in [
            // Glass on glass lies wholly on the glass below.
            (
                "textureLod(sampler2D(u_stack_mask, goosic_sampler), screen_uv(v_px), 0.0).r",
                "stacked",
            ),
            ("textureLod(sampler2D(u_scene, goosic_sampler),", "read(t0,"),
            (
                "textureLod(sampler2D(u_scene_blur, goosic_sampler),",
                "read(t1,",
            ),
            (
                "textureLod(sampler2D(u_scene_soft, goosic_sampler),",
                "read(t2,",
            ),
            ("textureLod(sampler2D(Texture, goosic_sampler),", "read(t0,"),
            // A column-major matrix times a column is a row times our matrix.
            (
                "SRGB_TO_P3 * decode_srgb(c)",
                "mul(decode_srgb(c), SRGB_TO_P3)",
            ),
            (
                "P3_TO_SRGB * decode_srgb(clamp(c, 0.0, 1.0))",
                "mul(decode_srgb(clamp(c, 0.0, 1.0)), P3_TO_SRGB)",
            ),
            ("discard;", "{ frag_color = 0; return; }"),
            // A global that changes.
            ("\nfloat g_light_scale", "\nstatic float g_light_scale"),
        ] {
            s = s.replace(glsl, hlsl);
        }
        for (glsl, hlsl) in [
            ("const", "static const"),
            ("mix", "lerp"),
            ("goosic_frag_color", "frag_color"),
            ("main", "glass_main"),
            ("mat3", "float3x3"),
            ("line", "line_"), // a keyword in HLSL
        ] {
            s = replace_word(&s, glsl, hlsl);
        }
        for n in 2..=4 {
            s = vectors(&s, &format!("vec{n}"), &format!("float{n}"));
        }
        format!("static float4 frag_color;\n{s}")
    }

    /// The D3D11 renderer melts a bar and four drops together where the wgpu renderer
    /// melts two surfaces, so the one function for the merged outline is swapped.
    /// The bar also grows into a panel, so what is done only to capsules fades out
    /// instead of switching off.
    fn melting_shapes(glass: &str) -> String {
        const OURS: &str = "
    float bar_shape(float2 p) {
        float d = sd_shape_ex(p, bar.zw, radius, smoothing);
        if (capsule > 0)
            d = lerp(d, sd_shape_ex(p, bar.zw, min(bar.z, bar.w), 0), capsule);
        return d;
    }

    float merged_sd_shape(float2 p, float2 half_size, float r) {
        float2 q = p + u_center;
        float d = bar_shape(q - bar.xy);
        [unroll] for (int i = 0; i < 4; i++)
            d = smooth_union(d, length(q - drops[i].xy) - drops[i].z, drops[i].w);
        return d;
    }

    ";
        let theirs = "float merged_sd_shape(";
        let next = "float corner_fix(";
        assert_eq!(
            glass.matches(theirs).count(),
            1,
            "merged_sd_shape moved in glass.frag"
        );
        assert_eq!(
            glass.matches(next).count(),
            1,
            "corner_fix moved in glass.frag"
        );
        let chord = "join_chord(p, half_size, u_radius)";
        assert_eq!(
            glass.matches(chord).count(),
            1,
            "join_chord moved in glass.frag"
        );
        glass
            .replace(
                chord,
                "capsule * join_chord(p, half_size, min(half_size.x, half_size.y))",
            )
            .replace(theirs, "float one_merged_sd_shape(")
            .replace(next, &format!("{OURS}{next}"))
    }

    fn is_word(c: char) -> bool {
        c.is_ascii_alphanumeric() || c == '_'
    }

    /// Replaces `word` where it stands alone with what `with` makes of the text
    /// after it.
    fn each_word(text: &str, word: &str, with: impl Fn(&str) -> String) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(word) {
            out.push_str(&rest[..at]);
            rest = &rest[at + word.len()..];
            if out.ends_with(is_word) || rest.starts_with(is_word) {
                out.push_str(word);
            } else {
                out.push_str(&with(rest));
            }
        }
        out + rest
    }

    fn replace_word(text: &str, word: &str, with: &str) -> String {
        each_word(text, word, |_| with.into())
    }

    /// `vecN` as a type or constructor. GLSL spreads a constructor's only argument
    /// over every component, which HLSL writes as a cast.
    fn vectors(text: &str, glsl: &str, hlsl: &str) -> String {
        each_word(text, glsl, |after| {
            let mut depth = 0;
            for c in after.chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ',' if depth == 1 => return hlsl.into(),
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
            if after.starts_with('(') {
                format!("({hlsl})")
            } else {
                hlsl.into()
            }
        })
    }

    fn compile(source: &str, entry: &str, target: &str) -> Result<Vec<u8>, String> {
        let name = CString::new(format!("{entry}.hlsl")).unwrap();
        let (entry, target) = (CString::new(entry).unwrap(), CString::new(target).unwrap());
        let (mut code, mut errors) = (None, None);
        unsafe {
            let result = D3DCompile(
                source.as_ptr() as _,
                source.len(),
                PCSTR(name.as_ptr() as _),
                None,
                None,
                PCSTR(entry.as_ptr() as _),
                PCSTR(target.as_ptr() as _),
                D3DCOMPILE_OPTIMIZATION_LEVEL3,
                0,
                &mut code,
                Some(&mut errors),
            );
            let bytes = |b: windows::Win32::Graphics::Direct3D::ID3DBlob| {
                std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize())
                    .to_vec()
            };
            match (result, code) {
                (Ok(()), Some(code)) => Ok(bytes(code)),
                (Err(e), _) => Err(errors.map_or(e.to_string(), |b| {
                    String::from_utf8_lossy(&bytes(b)).into_owned()
                })),
                _ => Err("no shader produced".into()),
            }
        }
    }
}
