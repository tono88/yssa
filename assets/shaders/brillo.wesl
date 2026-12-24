// El brillo de la pantalla: la lámina es de un solo color y quien multiplica
// es la mezcla (ver `brillo.rs`).
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0)
var<uniform> mitad: vec4<f32>;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(mitad.rgb, 1.0);
}
