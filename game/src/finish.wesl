// Last touch on the picture: a soft shoulder for bright things, a slightly
// darker rim, and the fade between screens.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Finish {
    // How dark the picture is, how gray, how strong the rim is, white flash.
    look: vec4<f32>,
    edge: vec4<f32>,
}
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
@group(0) @binding(2) var<uniform> finish: Finish;

// Smooth steps on a sloped edge more than a straight outline. Measure
// contrast on each axis relative to the strongest local change.
fn coverage(uv: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let dx = vec2(finish.edge.x, 0.0);
    let dy = vec2(0.0, finish.edge.y);
    let l = textureSampleLevel(picture, picture_sampler, uv - dx, 0.0).rgb;
    let r = textureSampleLevel(picture, picture_sampler, uv + dx, 0.0).rgb;
    let t = textureSampleLevel(picture, picture_sampler, uv - dy, 0.0).rgb;
    let b = textureSampleLevel(picture, picture_sampler, uv + dy, 0.0).rgb;
    let w = vec3(0.25, 0.625, 0.125);
    let delta = abs(vec4(dot(l - c, w), dot(r - c, w), dot(t - c, w), dot(b - c, w)));
    let across = max(delta.xz, delta.yw);
    let peak = max(across.x, across.y);
    let low = max(0.012, dot(c,w) * 0.12);
    if peak <= low {
        return c;
    }
    // Changes on just one axis get only a trace of neighbouring colour.
    let rise = min(across.x, across.y) / peak;
    let strength = smoothstep(low, 2.4 * low, peak) * (0.12 + 0.73 * smoothstep(0.08, 0.8, rise));
    return mix(c, 0.25 * (l + r + t + b), strength);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = textureSample(picture, picture_sampler, in.uv);
    var c = pixel.rgb;
    if finish.edge.x > 0.0 {
        c = coverage(in.uv, c);
    }
    c += vec3(1.0, 0.94, 0.8) * finish.look.w;
    let over = max(c - 0.75, vec3(0.0));
    c = select(c, 0.75 + 0.35 * (1.0 - exp(-over / 0.35)), c > vec3(0.75));
    let gray = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(c, vec3(gray) * vec3(0.92, 1.0, 0.96), finish.look.y);
    let q = in.uv * 2.0 - 1.0;
    let rim = dot(q * q, vec2(0.55, 0.45));
    c *= 1.0 - finish.look.z * rim * rim;
    c *= 1.0 - finish.look.x;
    // A trace of noise keeps dark slopes from showing steps.
    let noise = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715)))) - 0.5;
    c = pow(max(pow(max(c, vec3(0.0)), vec3(1.0 / 2.2)) + noise / 255.0, vec3(0.0)), vec3(2.2));
    // The alpha matters only for pictures with an empty ground.
    return vec4(c, pixel.a);
}
