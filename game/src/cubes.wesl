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
    // Cloud cover, wind, transparency and blend mode.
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
    @location(5) gloss: f32,
    @location(6) local: vec4<f32>,
}

@vertex
fn vertex(in: Corner) -> Point {
    var out: Point;
    let place = mesh_functions::get_world_from_local(in.instance);
    var p = mesh_functions::mesh_position_local_to_world(place, vec4(in.position, 1.0));
    if in.trait_.z != 0.0 {
        let gust = sin(globals.time * 1.1 + p.x * 0.6 + p.z * 0.35) + 0.5 * sin(globals.time * 2.7 + p.x * 1.7);
        let wind = 0.56 + 1.45*smoothstep(0.70,0.99,sin(globals.time*0.89+p.z*0.65+p.x*0.26));
        p.x += in.trait_.z * weather.air.y * gust * wind;
    }
    out.world = p;
    out.position = position_world_to_clip(p.xyz);
    out.normal = mesh_functions::mesh_normal_local_to_world(in.facing.xyz, in.instance);
    out.tint = pow(in.tint.rgb, vec3(2.2));
    out.sky = in.trait_.x;
    out.local = vec4(in.position * 24.0, in.facing.w * 127.0);
    out.gloss = in.trait_.w;
    out.glow = in.trait_.y * 2.0;
    return out;
}

// Glazed inlays follow the object through a turn or flight. Local space
// keeps the edge as clean on the title stage as in the overhead view.
fn inlay(p: vec4<f32>, base: vec3<f32>) -> vec3<f32> {
    let kind = i32(round(p.w));
    let ivory = vec3(0.96,0.79,0.52);
    let gold = vec3(0.98,0.52,0.035);
    if kind >= 1 && kind <= 3 {
        let v = p.xyz / (7.0 + p.w);
        let seam = min(abs(v.x), abs(v.y - 0.89));
        let lacquer = mix(base, vec3(0.26,0.093,0.034),0.33);
        var shell = select(base, lacquer,kind == 1);
        let edge = 1.0-smoothstep(0.07,0.094,seam);
        shell = mix(shell,select(gold,ivory,kind==1),edge);
        let eye = length(vec2(abs(v.x)-0.26,v.y-1.13));
        if v.z>0.0 {
            shell = mix(shell,vec3(0.028,0.011,0.012),1.0-smoothstep(0.105,0.13,eye));
        }
        return shell;
    }
    if kind==4 || kind==5 {
        let y=p.y-select(9.0,10.0,kind==5);
        let band=abs(abs(y)-1.34);
        let rope=abs(y)+abs(fract(p.x*0.22+p.z*0.15)*2.0-1.0)*1.46;
        return mix(base,ivory,1.0-smoothstep(0.23,0.38,min(band,rope-0.56)));
    }
    if kind==6 && p.y>9.0 {
        let r=length(p.xz);
        let a=atan2(p.x,p.z);
        let flower=abs(r-3.2-0.82*cos(8.0*a));
        let stripe=min(abs(p.y-13.3),abs(p.y-14.5));
        let ornament=select(stripe,min(flower,r-1.48),p.y>17.0);
        return mix(base,gold,1.0-smoothstep(0.25,0.44,ornament));
    }
    if kind==7 && p.y>11.0 {
        let q=abs(p.xz);
        let line=min(abs(max(q.x,q.y)-7.6),abs(q.x+q.y-4.0));
        let notch=min(line,length(q)-0.78);
        return mix(base,vec3(0.055,0.078,0.072),0.81*(1.0-smoothstep(0.15,0.42,notch)));
    }
    if kind==8 {
        let a=atan2(p.x,p.z);
        let rib=smoothstep(0.80,0.94,cos(a*6.0));
        return mix(base,vec3(0.82,1.0,0.53),rib*0.72);
    }
    return base;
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
    if n.y > 0.5 && (p.y < 0.12 || (in.local.w == 7.0 && p.y < 0.7)) {
        let shade = textureSampleLevel(map, map_sampler, vec2(0.5 + clamp(spot.x, 0.01, 0.99) * 0.5, spot.y), 0.0).r;
        sun *= 1.0 - shade;
    }

    let fill = mix(weather.ground.rgb, weather.sky.rgb, 0.5 + 0.5 * n.y);
    let fire = near.rgb * 3.0 / (1.0 + max(p.y - 0.6, 0.0));
    var light = weather.warm.rgb * sun + fill * in.sky * close + fire * (0.55 + 0.45 * in.sky);
    if in.glow > 0.0 {
        light = light * 0.35 + in.glow;
    }
    let eye = vec3(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z);
    let h = normalize(eye + weather.sun.xyz);
    let s = max(dot(n,h),0.0);
    let edge = clamp(1.0-dot(eye,n),0.0,1.0);
    let rim = edge * edge * edge;
    let s2 = s*s;
    let s4 = s2*s2;
    let s8 = s4*s4;
    let s16 = s8*s8;
    let sheen = in.gloss * (weather.warm.rgb * sun * s8*s*(0.33*s16*s16+0.1) + weather.sky.rgb * rim * 0.22);
    return vec4(inlay(in.local,in.tint) * light + sheen, 1.0-weather.air.z);
}
