// Matte cubes in the light of a warm sun and a cool sky. Fire and contact
// shadows come from a small map of the field instead of separate lights, so
// their number does not matter.
import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::{globals, view},
    shadows::fetch_directional_shadow,
    view_transformations::position_world_to_clip,
};

struct Weather {
    // Toward the sun.
    sun: vec4<f32>,
    warm: vec4<f32>,
    sky: vec4<f32>,
    ground: vec4<f32>,
    // Corner of the map and one over its size.
    map: vec4<f32>,
    // Strength of the drifting shade of clouds, of the wind.
    air: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> weather: Weather;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;

struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(1) facing: vec4<f32>,
    @location(2) tint: vec4<f32>,
    // Sky seen, own light halved, sway.
    @location(3) trait_: vec4<f32>,
}
struct Point {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tint: vec3<f32>,
    @location(3) sky: f32,
    @location(4) glow: f32,
}

@vertex
fn vertex(in: Corner) -> Point {
    var out: Point;
    let place = mesh_functions::get_world_from_local(in.instance);
    var p = mesh_functions::mesh_position_local_to_world(place, vec4(in.position, 1.0));
    let gust = sin(globals.time * 1.1 + p.x * 0.6 + p.z * 0.35) + 0.5 * sin(globals.time * 2.7 + p.x * 1.7);
    p.x += in.trait_.z * weather.air.y * gust;
    out.world = p;
    out.position = position_world_to_clip(p.xyz);
    out.normal = mesh_functions::mesh_normal_local_to_world(in.facing.xyz, in.instance);
    out.tint = pow(in.tint.rgb, vec3(2.2));
    out.sky = in.trait_.x;
    out.glow = in.trait_.y * 2.0;
    return out;
}

@fragment
fn fragment(in: Point) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let p = in.world;

    var sun = dot(n, weather.sun.xyz);
    if sun > 0.0 {
        let depth = dot(vec4(
            view.view_from_world[0].z,
            view.view_from_world[1].z,
            view.view_from_world[2].z,
            view.view_from_world[3].z,
        ), p);
        sun *= fetch_directional_shadow(0u, p, n, depth, in.position.xy);
        let t = globals.time * 0.06;
        let cloud = sin(p.x * 0.31 + t * 2.3) * sin(p.z * 0.27 - t * 1.7 + 0.8 * sin(p.x * 0.17 - t));
        sun *= 1.0 - weather.air.x * smoothstep(0.0, 0.7, cloud);
    } else {
        sun = 0.0;
    }

    // The left half of the map holds light and closeness, the right half the
    // shade below things in the air.
    let spot = (p.xz + n.xz * 0.3 - weather.map.xy) * weather.map.zw;
    let near = textureSampleLevel(map, map_sampler, vec2(clamp(spot.x, 0.01, 0.99) * 0.5, spot.y), 0.0);
    let close = 1.0 - 0.62 * near.a * (1.0 - smoothstep(0.05, 0.62, p.y));
    if n.y > 0.5 && p.y < 0.12 {
        let shade = textureSampleLevel(map, map_sampler, vec2(0.5 + clamp(spot.x, 0.01, 0.99) * 0.5, spot.y), 0.0).r;
        sun *= 1.0 - shade;
    }

    let fill = mix(weather.ground.rgb, weather.sky.rgb, 0.5 + 0.5 * n.y);
    let fire = near.rgb * 3.0 / (1.0 + max(p.y - 0.6, 0.0));
    var light = weather.warm.rgb * sun + fill * in.sky * close + fire * (0.55 + 0.45 * in.sky);
    if in.glow > 0.0 {
        light = light * 0.35 + in.glow;
    }
    return vec4(in.tint * light, 1.0);
}
