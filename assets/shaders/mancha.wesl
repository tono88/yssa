// La cápsula por dentro, pintada: los mismos escalones de luz de
// `cel_pastel.wesl`, con papel, aguadas y trazo de lápiz encima.
//
// La mancha va sujeta al sitio de cada cosa, no a la pantalla, y su tamaño
// crece con la distancia: lo de lejos y lo de cerca llevan el mismo grano,
// como en una lámina.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
};

struct Mancha {
    // x: escalones de luz; y: cuánto se lava hacia el blanco (0 a 1);
    // z: lo oscura que es la sombra (0 a 1); w: fuerza de la mancha (0 a 1).
    ajustes: vec4<f32>,
    // Hacia dónde está la luz (xyz) y brillo (w).
    luz: vec4<f32>,
    // x: cuánto se recoge el color en el borde de cada cara, de las que
    // llevan su dibujo de 0 a 1 (cajas); y: lo mismo donde la forma se pone
    // de canto; z: fuerza del trazo.
    borde: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> mancha: Mancha;
// r: aguada; g: grano del papel; b: trazo de lápiz.
@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var papel: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var papel_como: sampler;

/// El papel visto por la cara que más mira hacia aquí, mezclado en las
/// curvas. El trazo cae siempre hacia el mismo lado, mire a donde mire.
fn papel_en(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var w = pow(abs(n), vec3<f32>(8.0));
    w = w / (w.x + w.y + w.z);
    let s = select(vec3<f32>(-1.0), vec3<f32>(1.0), n >= vec3<f32>(0.0));
    return textureSampleLevel(papel, papel_como, vec2<f32>(-p.z * s.x, -p.y), 0.0).rgb * w.x
        + textureSampleLevel(papel, papel_como, vec2<f32>(p.x, p.z * s.y), 0.0).rgb * w.y
        + textureSampleLevel(papel, papel_como, vec2<f32>(p.x * s.z, -p.y), 0.0).rgb * w.z;
}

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
    let base = pbr_input.material.base_color;
    let n = normalize(pbr_input.N);

    // Qué trozo de papel toca: el tamaño dobla cada vez que dobla la
    // distancia, y entre uno y otro se funden.
    let origen = get_world_from_local(in.instance_index)[3].xyz;
    let p = in.world_position.xyz - origen;
    let lejos = log2(max(distance(view.world_position, in.world_position.xyz), 0.2));
    let paso = floor(lejos);
    let escala = 1.05 * exp2(-paso);
    let m = mix(
        papel_en(p * escala, n),
        papel_en(p * escala * 0.5, n),
        smoothstep(0.25, 0.75, lejos - paso),
    ) - 0.5;

    // Cuánto mira a la luz, en escalones, con el linde mojado.
    let escalones = max(mancha.ajustes.x, 1.0);
    let hacia_la_luz = dot(n, normalize(mancha.luz.xyz)) * 0.5 + 0.5 + m.r * 0.16;
    let u = hacia_la_luz * escalones + 0.5;
    let banda = (floor(u) + smoothstep(0.0, 0.22, fract(u)) - 1.0) / escalones;

    let claro = base.rgb * mancha.luz.w;
    let sombra = claro * mix(vec3<f32>(1.0), vec3<f32>(0.56, 0.60, 0.82), mancha.ajustes.z);
    var color = mix(sombra, claro * vec3<f32>(1.06, 1.03, 0.98), clamp(banda, 0.0, 1.0));
    color = mix(color, vec3<f32>(1.0), mancha.ajustes.y);

    // El color se recoge hacia los bordes, sin línea.
    var filo = 0.0;
@if(VERTEX_UVS_A) {
    let ancho = max(fwidth(in.uv), vec2<f32>(1e-5));
    let al_borde = min(in.uv, 1.0 - in.uv) / ancho;
    let cerca = min(al_borde.x, al_borde.y) + m.g * 5.0 + m.r * 6.0;
    filo = (1.0 - smoothstep(0.0, 7.0, cerca)) * mancha.borde.x;
}
    let canto = abs(dot(n, normalize(pbr_input.V)));
    filo = max(filo, (1.0 - smoothstep(0.12, 0.5, canto + m.r * 0.25)) * mancha.borde.y);

    // Aguada, grano y trazo oscurecen con el propio color; donde hay menos
    // agua asoma el papel.
    let fuerza = mancha.ajustes.w;
    let tinta = clamp(
        (m.r * 0.62 + m.g * 0.26) * fuerza + (m.b + 0.5) * mancha.borde.z + filo,
        -0.4, 0.75);
    if (tinta > 0.0) {
        color = color * mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.44, 0.50), tinta);
    } else {
        color = mix(color, vec3<f32>(1.0, 0.985, 0.94), -tinta * 0.7);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(color, base.a));
    return out;
}
