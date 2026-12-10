// Cel shading pastel para el círculo de los árboles (#68).
// Extiende el material estándar: la luz se parte en escalones planos, el
// color se lava hacia el pastel y el borde de cada forma lleva un contorno
// sepia. Sustituye al sombreado de acuarela en 3D.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Pastel {
    // x: escalones de luz; y: cuánto se lava hacia el blanco (0 a 1);
    // z: lo oscura que es la sombra (0 a 1); w: grosor del contorno (0 a 1).
    ajustes: vec4<f32>,
    // Color del contorno.
    contorno: vec4<f32>,
    // Hacia dónde está la luz principal de la sala (xyz) y brillo (w).
    luz: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> pastel: Pastel;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    let base = pbr_input.material.base_color;
    // La luz de la sala se calcula igual que siempre solo para respetar la
    // transparencia; el tono sale de escalones planos.
    let iluminado = apply_pbr_lighting(pbr_input);

    // Cuánto mira esta cara a la luz principal, en escalones.
    let escalones = max(pastel.ajustes.x, 1.0);
    let hacia_la_luz = dot(normalize(pbr_input.N), normalize(pastel.luz.xyz)) * 0.5 + 0.5;
    let banda = floor(hacia_la_luz * escalones + 0.5) / escalones;

    // Sombra plana y fría, luz plana y cálida; todo lavado hacia el pastel.
    // La sala está pensada para una luz fuerte: el brillo la repone.
    let claro = base.rgb * pastel.luz.w;
    let sombra = claro * mix(vec3<f32>(1.0), vec3<f32>(0.56, 0.60, 0.82), pastel.ajustes.z);
    var color = mix(sombra, claro * vec3<f32>(1.06, 1.03, 0.98), banda);
    color = mix(color, vec3<f32>(1.0), pastel.ajustes.y);

    // Contorno: donde la superficie se pone de canto a quien mira.
    let canto = abs(dot(normalize(pbr_input.N), normalize(pbr_input.V)));
    let linea = 1.0 - smoothstep(pastel.ajustes.w * 0.8, pastel.ajustes.w, canto);
    color = mix(color, pastel.contorno.rgb, linea * pastel.contorno.a);

    out.color = vec4<f32>(color, iluminado.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}

    return out;
}
