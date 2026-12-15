// The world has already been upscaled. Only the scene-depth lookup uses
// the render-pixel jitter. Geometry is positioned in unjittered display space.
Texture2D<float> sceneZ : register(t0);
Texture2D<float4> sceneColor : register(t1);
cbuffer Bike : register(b0) {
    row_major float4x4 toClip;
    float4 normalX; // w = wheel bead displacement, metres
    float4 normalY; // w = end of sidewall taper
    float4 normalZ; // contact: opacity, grade, max gap, -2 battery/-1 tire; mesh w = 0 generic, 1-4 Afterglow, 5-8 factory
    float4 eyeAndWhite;
    float4 scaleAndMax;
    float4 jitterAndReverse; // w = optional Ultra bar riser
    float4 meter; // common display-space center and stride, zero for copy-only targets
};

struct Varyings {
    float4 clipPos : SV_Position;
    float3 n : NORMAL;
    float4 tint : COLOR;
    float4 paint : TEXCOORD0; // stripe position, decal ID, specular weight, edge weight
};

// Hub-local YZ radius. The measured rotors stop at 120.4 mm, the rim
// runs from 223.3 to 247.3 mm and the shallowest tread begins at 286 mm.
void fitRim(inout float3 p, inout float3 n, float r) {
    float delta = normalX.w;
    float endRadius = normalY.w;
    if (delta == 0.0 || r <= .125 || r >= endRadius) return;
    float spokes = (r - .125) / (.222 - .125);
    float sidewall = (endRadius - r) / (endRadius - .248);
    float stretch = 1.0 + delta * saturate(min(spokes, sidewall)) / r;
    float slope = r < .222 ? delta / (.222 - .125)
                : r > .248 ? -delta / (endRadius - .248) : 0.0;
    // Inverse transpose along the radial and tangential directions.
    float2 axis = p.yz / r;
    float2 radial = axis * dot(n.yz, axis);
    n.yz = radial / (1.0 + slope) + (n.yz - radial) / stretch;
    p.yz *= stretch;
}

void raiseBars(inout float3 p, inout float3 n) {
    float lift = jitterAndReverse.w;
    // The grips sit 180–220 mm above and 66–106 mm behind the steering
    // pivot. Blend above the crown and fade out toward the headlamp.
    float h = saturate((p.y - .02) / .14);
    float z = saturate(p.z / .08);
    float rise = smoothstep(.02, .16, p.y);
    float back = 1.0 - smoothstep(0.0, .08, p.z);
    n.y /= 1.0 + lift * back * 6.0 * h * (1.0 - h) / .14;
    n.z += n.y * lift * rise * 6.0 * z * (1.0 - z) / .08;
    p.y += lift * rise * back;
}

// Materials in the two measured packs use flat sRGB IDs. Read them at
// the vertices, where the axle, spokes and rotor still share one silver.
float4 finishBike(float3 p, float3 n, float radius, float part, inout float3 color) {
    uint3 id = (uint3)round(color * 255.0);
    bool signaturePaint = normalZ.w < 4.5;
    float material = 0.0;
    float gloss = .056, edge = .37;
    if (part > 2.5) {
        if (all(id == uint3(17,17,17))) {
            // Graphite sidewall and a slightly dusty raised tread.
            color = lerp(float3(.074,.075,.082), float3(.124,.121,.117), smoothstep(.278,.312,radius));
            gloss = .009;
            edge = .075;
        } else if (all(id == uint3(38,39,49))) {
            // Restrict anodizing to the narrow rim lip, away from the tire.
            float3 lip = part < 3.5 ? float3(.14,.62,.65) : float3(.74,.23,.39);
            if (!signaturePaint) lip = float3(.35,.36,.38);
            float stripe = smoothstep(.225,.233,radius) * (1.0 - smoothstep(.234,.245,radius));
            color = lerp(float3(.108,.122,.16), lip, stripe);
            gloss = .074;
            edge = .22;
        } else if (all(id == uint3(175,180,186))) {
            // Keep the axle dark inside the hub, machine a brighter braking
            // surface and leave the fine spokes a muted brushed steel.
            float rotor = smoothstep(.046,.070,radius) * (1.0 - smoothstep(.120,.141,radius));
            color = lerp(float3(.22,.24,.27), float3(.42,.44,.47), smoothstep(.035,.15,radius));
            color = lerp(color, float3(.55,.56,.57), rotor);
            gloss = .046 + .068 * rotor;
            edge = .24;
        } else if (all(id == uint3(102,103,116))) {
            color = float3(.34,.315,.28);
            gloss = .074;
        }
    } else if (part < 1.5 && all(id == uint3(39,37,43))) {
        // A soft suede crown over darker vinyl sides. This uses the unlit
        // local normal so the two finishes stay registered as the bike leans.
        color = lerp(float3(.105,.094,.112), float3(.215,.202,.217), smoothstep(.12,.84,n.y));
        gloss = .015;
        edge = .17;
    } else if (all(id == uint3(175,180,186)) || all(id == uint3(218,221,226))) {
        color = float3(.56,.59,.625);
        gloss = .126;
    } else if (all(id == uint3(255,255,255))) {
        color = float3(.855,.829,.775);
        gloss = .03;
        edge = .10;
    } else if (all(id == uint3(38,39,49))) {
        color = signaturePaint ? float3(.088,.094,.154) : float3(.125,.132,.146);
    } else if (all(id == uint3(68,69,81))) {
        color = signaturePaint ? float3(.17,.19,.285) : float3(.24,.25,.275);
    } else if (all(id == uint3(246,246,248))) {
        color = signaturePaint ? float3(.13,.105,.235) : float3(.79,.786,.763);
        material = signaturePaint ? 1.0 : 0.0;
    } else if (id.r == 255 && id.g == 232 && (id.b == 26 || id.b == 27)) {
        color = signaturePaint ? float3(.135,.765,.76) : float3(.90,.715,.115);
        material = signaturePaint ? 2.0 : 0.0;
    }
    // Local coordinates keep both sides registered through steering and lean.
    return float4((p.z - .60 * p.y) / .315, material, gloss, edge);
}

Varyings projectBike(float3 objectPos : POSITION, float3 n : NORMAL, float4 tint : COLOR,
                     uint vertexID : SV_VertexID, uint instanceID : SV_InstanceID) {
    Varyings v;
    if (normalZ.w < 0.0) {
        // Two triangles covering the projected patch bounds. Depth zero
        // fails against every positive bike sample in our private D32.
        float2 corner = float2(vertexID == 1 ? 1.0 : 0.0, vertexID == 2 ? 1.0 : 0.0);
        if (instanceID != 0) corner = 1.0 - corner;
        v.clipPos = float4(lerp(normalX.xy, normalX.zw, corner), 0.0, 1.0);
        v.n = 0.0;
        v.tint = 0.0;
        v.paint = 0.0;
        return v;
    }
    float part = normalZ.w > 4.5 ? normalZ.w - 4.0 : normalZ.w;
    float r = 0.0;
    if (normalX.w != 0.0 || part > 2.5) {
        r = length(objectPos.yz);
        fitRim(objectPos, n, r);
    }
    v.paint = float4(0.0, 0.0, .18, 1.0);
    if (normalZ.w > 0.5)
        v.paint = finishBike(objectPos, n, r, part, tint.rgb);
    if (jitterAndReverse.w > 0.0)
        raiseBars(objectPos, n);
    v.clipPos = mul(float4(objectPos, 1.0), toClip);
    // Our D32 is always reverse-Z. Preserve the scene's actual convention
    // separately so the comparison also works with forward-Z guides.
    if (jitterAndReverse.z < 0.5)
        v.clipPos.z = v.clipPos.w - v.clipPos.z;
    v.n = n.x * normalX.xyz + n.y * normalY.xyz + n.z * normalZ.xyz;
    v.tint = tint;
    return v;
}

float3 speedStripes(float3 color, float2 paint, float footprint) {
    // Three oblique cuts in the fairing, with a finer sunset pinstripe.
    // Fade the pattern away before it becomes subpixel noise in motion.
    float aa = clamp(footprint * .5, .001, .06);
    float phase = frac(paint.x);
    float3 widths = float3(.122,.064,.024);
    float3 bands = 1.0 - smoothstep(widths - aa, widths + aa, abs(phase - float3(.22,.46,.60)));
    float3 first = paint.y > 1.5 ? float3(.13,.105,.235) : float3(.135,.765,.76);
    float3 coated = lerp(color, first, bands.x);
    coated = lerp(coated, float3(.92,.17,.455), bands.y);
    coated = lerp(coated, float3(.945,.645,.285), bands.z);
    return lerp(coated, color, smoothstep(.05, .17, footprint));
}

float3 pq(float3 rgb) {
    float3 bt2020 = float3(
        dot(rgb, float3(.627404, .329283, .043313)),
        dot(rgb, float3(.069097, .919540, .011363)),
        dot(rgb, float3(.016391, .088013, .895596)));
    float3 v = pow(saturate(bt2020 * (eyeAndWhite.w / 10000.0)), 0.1593017578125);
    return pow((0.8359375 + 18.8515625 * v) / (1.0 + 18.6875 * v), 78.84375);
}

// On contact draws the four matrix rows map unjittered clip coordinates
// back to metres along the axle, along the wheel and above the road.
bool roadPoint(int2 texel, out float3 p) {
    p = 0.0;
    if (any(texel < 0) || any(float2(texel) > scaleAndMax.zw)) return false;
    float d = sceneZ.Load(int3(texel, 0));
    if (!(d > 0.0 && d < 1.0)) return false;
    if (jitterAndReverse.z < 0.5) d = 1.0 - d;
    float2 ndc = (float2(texel) + .5 - jitterAndReverse.xy) * normalY.xy + float2(-1.0, 1.0);
    float4 q = mul(float4(ndc, d, 1.0), toClip);
    if (!(q.w > .049 && q.w < 1.6)) return false;
    p = q.xyz / q.w;
    // Battery shadow follows the measured grade between the tire patches.
    p.z -= normalZ.y * p.y;
    return abs(p.z) < normalZ.z;
}

// A two-texel baseline can span over 10 cm on a flat road at a low chase
// angle. Use one real guide texel and try the opposite side at a curb,
// occluder or screen edge. Never bridge a depth discontinuity.
bool roadStep(int2 texel, float3 p, out float3 delta) {
    float3 neighbor;
    bool valid = roadPoint(texel, neighbor);
    delta = neighbor - p;
    float len2 = dot(delta, delta);
    return valid && len2 > 0.0 && len2 <= .01 && delta.z * delta.z < .2 * len2;
}

bool roadAxis(int2 t, int2 axis, float3 p, out float3 delta) {
    [branch] if (roadStep(t + axis, p, delta)) return true;
    // Either sign is fine: the surface test uses the squared normal.
    return roadStep(t - axis, p, delta);
}

float tireContact(float2 screen) {
    int2 t = (int2)floor(screen * scaleAndMax.xy + jitterAndReverse.xy);
    float3 p, dx, dy;
    if (!roadPoint(t, p)) return 0.0;
    float2 ellipse = p.xy * normalY.zw;
    float feather = saturate(1.0 - dot(ellipse, ellipse));
    if (feather <= 0.0) return 0.0;
    // Test actual guide texels, not screen derivatives. Upscaling can
    // otherwise give adjacent pixels identical depths and a zero normal.
    if (!roadAxis(t, int2(1,0), p, dx)) return 0.0;
    if (!roadAxis(t, int2(0,1), p, dy)) return 0.0;
    float3 surface = cross(dx, dy);
    float area2 = dot(surface, surface);
    if (!(area2 > 1e-14 && surface.z * surface.z > .8 * area2)) return 0.0;
    float2 inner = ellipse * float2(2.0, 2.45);
    float core = saturate(1.0 - dot(inner, inner));
    float gap = 1.0 - smoothstep(.014, normalZ.z, abs(p.z));
    if (normalZ.w < -1.5) return normalZ.x * gap * feather * feather;
    // The opaque tread hides most of the core at chase-camera angles.
    // Spread a little weight into the penumbra, preserving the center,
    // a smooth zero at the edge, and the same depth and surface tests.
    float soft = feather * feather * (2.0 - feather);
    return normalZ.x * gap * (.56 * soft + .44 * core * core);
}

// Meter a broad patch of the original, pre-UI scene around the two hubs.
// Twelve coherent reads shared by the whole draw. Use display values as
// a bounded exposure cue, never as linear light or as a decal. Exclude
// the middle column (rider), and limit any one headlight's influence.
float3 streetLight() {
    if (meter.z == 0.0) return 1.0;
    float3 samples = 0.0;
    [unroll] for (int i = 0; i < 12; ++i) {
        int col = i % 4;
        float2 offset = float2(col < 2 ? col - 2 : col - 1, i / 4 - 1);
        float3 rgb = sceneColor.Load(int3(int2(meter.xy + offset * meter.zw), 0)).rgb;
        samples += min(rgb, eyeAndWhite.w > 0.0 ? .55 : .63);
    }
    float3 area = samples / 12.0;
    float gray = dot(area, float3(.23,.67,.10));
    float light = eyeAndWhite.w > 0.0 ? smoothstep(.13,.47,gray) : smoothstep(.025,.46,gray);
    // Subtle ambient color only. A passing red car must not repaint the bike.
    float3 tint = clamp((area - gray) * .90, -.105, .105);
    return lerp(.14, 1.04, light) * (1.0 + tint);
}

float4 shadeBike(Varyings v) : SV_Target {
    float footprint = fwidth(v.paint.x);
    [branch] if (normalZ.w < 0.0)
        return float4(0.0, 0.0, 0.0, tireContact(v.clipPos.xy));
    float2 uv = v.clipPos.xy * scaleAndMax.xy + jitterAndReverse.xy;
    int2 texel = (int2)clamp(floor(uv), 0.0, scaleAndMax.zw);
    float z = sceneZ.Load(int3(texel, 0));
    if (jitterAndReverse.z < 0.5)
        z = 1.0 - z;
    // Rider, street and everything between camera and bike occlude it.
    // No early depth writes: discarded fragments must not mask other parts.
    if (!(z >= 0.0 && z <= v.clipPos.z) || v.tint.a < 0.5)
        discard;

    float3 n = v.n * rsqrt(max(dot(v.n, v.n), 1e-10));
    float3 eye = eyeAndWhite.xyz;
    if (dot(n, eye) < 0.0)
        n = -n;
    float3 key = normalize(float3(-0.5, 0.3, 0.8));
    float3 sky = lerp(float3(.24, .20, .18), float3(.72, .82, .95), n.z * .5 + .5);
    float wrap = saturate(dot(key, n));
    float spec = pow(saturate(dot(n, normalize(key + eye + 1e-5))), 42.0);
    float rim = pow(1.0 - saturate(dot(n, eye)), 4.0);
    float3 paint = v.tint.rgb;
    if (v.paint.y > .5)
        paint = speedStripes(paint, v.paint.xy, footprint);
    float3 base = pow(saturate(paint), 2.2);
    float3 radiance = base * (sky + float3(.66, .58, .51) * wrap)
        + spec * v.paint.z + rim * v.paint.w * float3(.035, .051, .075);
    if (normalZ.w > .5) {
        // The local bake occupies alpha only on the two opaque, measured
        // rigs. Keep specular response on open metal and soften recesses.
        float3 reflected = reflect(-eye, n);
        float band = smoothstep(-.09, .10, reflected.z) * (1.0 - smoothstep(.11, .58, reflected.z));
        float3 clearSky = float3(.135,.18,.235) * band * v.paint.z;
        radiance = (radiance + clearSky) * streetLight() * saturate(v.tint.a);
        // Compress bright reflections before SDR or PQ encoding so small
        // highlights retain color instead of clipping to a white plate.
        float3 high = max(radiance - .55, 0.0);
        radiance = min(radiance, .55) + high / (1.0 + high * 2.5);
    }
    if (eyeAndWhite.w > 0.0)
        return float4(pq(radiance), 1.0);
    return float4(pow(saturate(radiance), 1.0 / 2.2), 1.0);
}
