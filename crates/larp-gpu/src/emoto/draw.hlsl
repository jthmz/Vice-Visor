// The world has already been upscaled. Only the scene-depth lookup uses
// the render-pixel jitter. Geometry is positioned in unjittered display space.
cbuffer BarFit : register(b1) {
    float gripReach;
    float beeLamps; // parked 0, rider 1, brake held 2
};
Texture2D<float> sceneZ : register(t0);
Texture2D<float4> sceneColor : register(t1);
Texture2D<float2> bikeMask : register(t2); // coverage, blocker height
SamplerState maskFilter : register(s0);
cbuffer Bike : register(b0) {
    row_major float4x4 toClip;
    float4 normalX; // w = wheel bead, steering grip height or rider compensation
    float4 normalY; // w = wheel taper end, crown ratio or negative frame profile
    float4 normalZ; // road: opacity, grade, gap, -5 sun only/-4 ambient/-3 cast/-2 battery/-1 tire; mesh w = 0 generic, 1-4 Afterglow, 5-8 factory
    float4 eyeAndWhite;
    float4 scaleAndMax;
    float4 jitterAndReverse; // w = grip lift, grounded wheel radius or scooter afterburner
    float4 meter; // common display-space center and stride, zero for copy-only targets
    float4 sun; // toward the sun in world space, effective direct strength
    // Mesh draws alias these last three road constants as object-to-mask UV and height.
    float4 shadowRect; // road-space center and reciprocal dimensions
    float4 frontFoot; // tire contact and horizontal axle direction
    float4 rearFoot;
};

struct Varyings {
    float4 clipPos : SV_Position;
    float3 n : NORMAL;
    float4 tint : COLOR;
    float4 paint : TEXCOORD0; // stripe + ID or negative-Y drive UV, specular weight, edge weight
    float4 finish : TEXCOORD1; // highlight exponent, metal response, lamp fill, clear coat
    float3 toEye : TEXCOORD4;
    float3 lightSpace : TEXCOORD5;
};

// Hub-local YZ radius. Leave Ember's 135 mm rotor and 128 mm sprocket
// untouched, including the hardware on the rotor's outer edge.
void fitRim(inout float3 p, inout float3 n, float r, float2 band) {
    float delta = normalX.w;
    float endRadius = normalY.w;
    float inner = normalZ.w > 20.5 ? .136 : .125;
    if (delta == 0.0 || r <= inner || r >= endRadius) return;
    float spokes = (r - inner) / (band.x - inner);
    float sidewall = (endRadius - r) / (endRadius - band.y);
    float stretch = 1.0 + delta * saturate(min(spokes, sidewall)) / r;
    float slope = r < band.x ? delta / (band.x - inner)
                : r > band.y ? -delta / (endRadius - band.y) : 0.0;
    // Inverse transpose along the radial and tangential directions.
    float2 axis = p.yz / r;
    float2 radial = axis * dot(n.yz, axis);
    n.yz = radial / (1.0 + slope) + (n.yz - radial) / stretch;
    p.yz *= stretch;
}

void fitBars(inout float3 p, inout float3 n) {
    float lift = jitterAndReverse.w;
    if (normalZ.w > 20.5) {
        // Z reach instead of Y lift. Move both grips and the controls as
        // a single unit, fading to zero at the rigid head tube.
        float t = saturate((p.y - .025) / .125);
        p.z += lift * t * t * (3.0 - 2.0 * t);
        n.y -= n.z * lift * (6.0 / .125) * t * (1.0 - t);
        return;
    }
    if (lift < 0.0) {
        // The Light's switches, levers and grips move as one beyond
        // 255 mm. Bend the bare bars, leaving the clamps and lamp fixed.
        float t = saturate((abs(p.x) - .078) / .177);
        float h = saturate((p.y - .045) / .08);
        float upper = h * h * (3.0 - 2.0 * h);
        float delta = lift * t * t * (3.0 - 2.0 * t);
        n.y /= 1.0 + delta * (6.0 / .08) * h * (1.0 - h);
        n.x -= sign(p.x) * lift * (6.0 / .177) * t * (1.0 - t) * upper * n.y;
        p.y += delta * upper;
        return;
    }
    // Keep the Ultra's grips, guards and upper cable run on the same
    // plateau. Fade out toward the headlamp, clear of the cable bend.
    float h = saturate((p.y - .02) / .12);
    float z = saturate((p.z - .026) / .09);
    float rise = smoothstep(.02, .14, p.y);
    float back = 1.0 - smoothstep(.026, .116, p.z);
    n.y /= 1.0 + lift * back * 6.0 * h * (1.0 - h) / .12;
    n.z += n.y * lift * rise * 6.0 * z * (1.0 - z) / .09;
    p.y += lift * rise * back;
}

// Personal grip trim, after the fixed model correction. The widest
// instrument bracket ends at 128 mm. Finish the bend before the levers
// and clear the whole crown, front blade and lower cable attachments.
void trimGrips(inout float3 p, inout float3 n) {
    float x = saturate((abs(p.x) - .130) / .090);
    float y = saturate((p.y - .045) / .075);
    float side = x*x*(3.0 - 2.0*x);
    float top = y*y*(3.0 - 2.0*y);
    float trim = normalX.w;
    // Inverse transpose of the bend. At -20 mm on the smallest
    // frame the vertical derivative is still at least 0.5.
    float slope = side * (6.0/.075) * y*(1.0-y);
    n.y = (n.y - gripReach * slope * n.z) / (1.0 + trim * slope);
    n.x -= (trim * n.y + gripReach * n.z) * top * sign(p.x) * (6.0/.090) * x*(1.0-x);
    p.yz += float2(trim, gripReach) * side * top;
}

// The axle follows the road by stretching the steering matrix below
// the fork crown. Cancel that stretch on the rigid controls above it.
// A short C1 transition leaves the crown and its normals continuous.
void stabilizeControls(inout float3 p, inout float3 n) {
    float t = saturate(p.y / .045);
    float blend = t * t * (3.0 - 2.0 * t);
    float change = normalY.w - 1.0;
    // A turned fork changes length toward an axle that does not slide
    // when the rider sits. Obtain its lateral and longitudinal shear
    // from the dual basis and cancel it above the crown, in both passes.
    float2 shift = float2(dot(normalX.xyz,normalY.xyz),dot(normalZ.xyz,normalY.xyz))
                 * (normalY.w / max(dot(normalY.xyz,normalY.xyz),1e-8));
    float derivative = blend + 6.0 * t * t * (1.0 - t);
    p.xz += shift * (p.y * blend);
    p.y *= 1.0 + change * blend;
    n.y = (n.y - derivative * dot(n.xz,shift)) / (1.0 + change * derivative);
}

// A smaller frame can otherwise force its front guard through the
// full-size tire. normalY is the dual of the turned, telescoping fork:
// its length converts metres into local Y in the camera and shadow pass.
// Ramp the correction from the crown to the underside of the blade.
void clearFrontTire(inout float3 p, inout float3 n) {
    bool light = jitterAndReverse.w < 0.0;
    bool arctic = normalZ.w > 28.5;
    bool ember = normalZ.w > 20.5 && !arctic;
    float tread = arctic || ember ? .347 : (light ? .3113 : .3213);
    float drop = arctic ? .602 : (ember ? .6478094 : (light ? .5602695 : .62748));
    float underside = arctic ? .115 : (ember ? .11 : (light ? .118 : .139));
    float lift = max(0.0, (tread + .013) * length(normalY.xyz) - (drop - underside));
    float run = arctic ? .165 : (ember ? .105 : .205);
    float t = (p.z - (ember ? .095 : .025)) / run;
    p.y += lift * saturate(t);
    if (t > 0.0 && t < 1.0) n.z -= (lift / run) * n.y;
}

// Reverse the shear about each shell's seat-to-crown line in fitting::place.
// Follow the sprocket, pinion, arm pivot and lower clevis in source metres.
void fitShell(inout float3 p, inout float3 n, float joint, bool ember, bool arctic) {
    float2 rate = 0.0;
    float follow = joint;
    if (joint == -1.0 || joint == -2.0) {
        float pivot = arctic ? (joint == -1.0 ? -.1553 : -.134) :
                      ember ? (joint == -1.0 ? -.204 : -.114) : (joint == -1.0 ? -.147 : -.026);
        rate.y = rcp((arctic ? -.640 : (ember ? -.742 : -.630)) - pivot);
        follow = (p.z - pivot) * rate.y;
    } else if (joint == -3.0) {
        rate.x = arctic ? (.0767 / .4847) / -.275 : (ember ? (.081 / .538) / -.367 : (.102 / .483) / -.316);
        follow = (p.y - (arctic ? .779 : (ember ? .799 : .660))) * rate.x;
    }
    // XE saddle (.870, -.169), crown (.949, .353), axle (.319, -.640).
    float slope = arctic ? .15134100 : (ember ? .01502710 : .07251016);
    float intercept = arctic ? .89557663 : (ember ? .98894531 : .82919365);
    float axle = arctic ? -.47971839 : (ember ? -.63779520 : -.49208368);
    float change = normalX.w;
    float dy = 1.0 + change * (1.0 - axle * rate.x);
    float dz = change * (-slope - axle * rate.y);
    p.y += change * (p.y - slope * p.z - intercept - axle * follow);
    n.y /= dy;
    n.z -= dz * n.y;
}

void fitRider(inout float3 p, inout float3 n, bool saddle, float joint) {
    bool light = normalY.w > -1.5;
    float slope = light ? .1025908 : .0725577;
    if (joint == 2.0) {
        // The rear hugger is axle-mounted. The wheel stays full size at
        // any rider scale, so give its shell and brackets that same size.
        // Cancel the frame shear around the moving hub, without wheel spin.
        float scale = -normalY.w * (light ? 1.0 : .5);
        float invStretch = (1.0 + normalX.w) / (light ? 1.075 : .980);
        float2 hub = light ? float2(.3113, -.6275) : float2(.3273, -.690);
        float2 offset = (p.yz - hub) / scale;
        float shear = (1.0 - invStretch) * slope;
        p.x /= scale;
        p.yz = hub + float2(offset.x * invStretch + shear * offset.y, offset.y);
        n.y /= invStretch;
        n.z -= shear * n.y;
        return;
    }
    if (joint == 3.0) {
        // Tuck the guard toward the case around its upper attachment,
        // keeping the plate and both raised side flanges together.
        float mount = light ? .470 : .550;
        float fit = light ? .91 : .95;
        p.y = mount + (p.y - mount) * fit;
        n.y /= fit;
        joint = 0.0;
    }
    // Translate the entire saddle together, keeping the long side faces
    // planar and the nose tucked into the overlapping bodywork.
    if (!light && saddle) p.z += .012;

    // fitting::place uses the line through the seat and fork crown as
    // its hinge. Undo the variable part of that stretch on the entire
    // rigid frame. Leave only the lower rear assembly following the hub.
    // The wheel matrices and the exact axle positions remain unchanged.
    float intercept = light ? .8395207 : .9216862;
    float axle = light ? -.4638449 : -.5443214;
    // An affine weight over each whole swingarm face preserves its
    // winding even at the suspension limits. Hardware moves as a unit.
    float pivot = light ? -.160 : -.200;
    float rate = joint < 0.0 ? rcp((light ? -.6275 : -.690) - pivot) : 0.0;
    float follow = joint < 0.0 ? (p.z - pivot) * rate : joint;
    float change = normalX.w;
    float dy = 1.0 + change;
    float dz = change * (-slope - axle * rate);
    p.y += change * (p.y - slope * p.z - intercept - axle * follow);
    n.y /= dy;
    n.z -= dz * n.y;
}

// Materials in the two measured packs use flat sRGB IDs. Read them at
// the vertices, where the axle, spokes and rotor still share one silver.
float4 finishBike(float3 p, float3 n, float radius, float part, float joint,
                  inout float3 color, out float4 finish) {
    uint3 id = (uint3)round(color * 255.0);
    bool signaturePaint = normalZ.w < 4.5 || normalZ.w > 32.5;
    float material = 0.0;
    float position = (p.z - .60 * p.y) / .315;
    float gloss = .056, edge = .37;
    finish = float4(36.0, 0.0, 0.0, 0.0);
    if (part > 2.5) {
        // XE wheels use the same material IDs but different beads and sidewalls.
        // Normalize just the tire and rim paint, leaving rotor geometry in metres.
        float band = radius;
        if (normalZ.w > 28.5) {
            float beadRadius = part == 3.0 ? .2667 : .2286;
            float tireRadius = part == 3.0 ? .347 : .319;
            band = .2413 + (radius - beadRadius) * .070 / (tireRadius - beadRadius);
        }
        if (all(id == uint3(17,17,17))) {
            // Slightly polished sidewall, warm scrubbed tread and a dark
            // bead. Work in the source radius so rim changes keep the fit.
            float tread = smoothstep(.281,.308,band);
            float bead = smoothstep(.244,.262,band);
            // The sidewall bows 35-45 mm out from the wheel centre plane
            // depending on the tire. Let its normal pick out the shoulder
            // instead of painting a narrow line at a fixed radius.
            float side = smoothstep(.70,.98,abs(n.x)) * bead;
            float crown = side * (1.0 - tread);
            // Raised blocks catch road dust. Their cut faces stay dark.
            float cap = smoothstep(.26,.83,abs(dot(n.yz, p.yz) / max(.20,length(p.yz))));
            color = lerp(float3(.137,.141,.151), float3(.212,.196,.179), tread * cap);
            color *= (.76 + .24*bead + .13*crown) * (1.0 - .22*tread*(1.0-cap));
            gloss = .016 + .044*crown;
            edge = .12 + .14*crown;
            finish.x = 10.0 + 11.0*crown;
            position = (band - .25) / .03;
            material = 5.0;
        } else if (all(id == uint3(38,39,49))) {
            // Restrict anodizing to the narrow rim lip, away from the tire.
            float3 lip = part < 3.5 ? float3(.14,.62,.65) : float3(.74,.23,.39);
            if (!signaturePaint) lip = float3(.35,.36,.38);
            float stripe = smoothstep(.225,.233,band) * (1.0 - smoothstep(.234,.245,band));
            color = lerp(float3(.174,.185,.226), lip, stripe);
            gloss = .12;
            edge = .28;
            finish = float4(86.0,.76,0.0,.45);
        } else if (all(id == uint3(175,180,186))) {
            // Keep the axle dark inside the hub, machine a brighter braking
            // surface and leave the fine spokes a muted brushed steel.
            float rotor = smoothstep(.046,.070,radius) * (1.0 - smoothstep(.120,.141,radius));
            color = lerp(float3(.295,.319,.353), float3(.46,.49,.52), smoothstep(.035,.15,radius));
            color = lerp(color, float3(.737,.757,.780), rotor);
            // The measured rotor ends at 120.4 mm. Catch the sky
            // along the slender spoke tips without whitening the hub.
            float wire = smoothstep(.145,.217,radius);
            color = lerp(color, float3(.736,.759,.79), wire);
            gloss = .065 + .092 * rotor;
            edge = .24 + .13 * wire;
            finish.xy = float2(40.0 + 52.0 * rotor,.93);
        } else if (all(id == uint3(102,103,116))) {
            color = float3(.435,.452,.484);
            gloss = .098;
            finish.xy = float2(56.0,.81);
            // Only the Bee rear sprocket uses this grey on the drive side.
            // The rotor and spokes are separate silver geometry. Keep the
            // hub-local YZ pair so the machined edge follows the real teeth.
            if (part == 4.0 && p.x < -.055 && p.x > -.067 && radius > .033 && radius < .121) {
                float tooth = p.x < -.061 ? .12044 : .10039;
                position = p.y / tooth;
                material = p.z / tooth - 3.0;
                color = float3(.689,.484,.269);
                gloss = .139;
                finish = float4(75.0,.84,0.0,.17);
            }
        }
    } else if (part > 1.5 && all(id == uint3(217,153,71))) {
        // Anodized stanchions. Darker at the dust seal, with a warm
        // reflected band that moves with the camera around the tube.
        color = lerp(float3(.504,.264,.068), float3(.898,.674,.344),
                     smoothstep(-.31,-.22,p.y));
        gloss = .256;
        edge = .48;
        finish = float4(113.0,.91,0.0,.34);
    } else if (part < 1.5 && all(id == uint3(39,37,43))) {
        // A soft suede crown over darker vinyl sides. This uses the unlit
        // local normal so the two finishes stay registered as the bike leans.
        float suede = smoothstep(.12,.84,n.y);
        color = lerp(float3(.125,.124,.142), float3(.191,.177,.18), suede);
        gloss = lerp(.041,.016,suede);
        edge = lerp(.27,.18,suede);
        finish.x = lerp(35.0,9.0,suede);
        position = (p.z + .16 * abs(p.x)) / .049;
        material = 4.0;
    } else if (all(id == uint3(17,17,17)) || all(id == uint3(23,24,27)) ||
               all(id == uint3(39,37,43))) {
        // Soft rubber around the grips and wire runs.
        color = float3(.116,.114,.129);
        gloss = .022;
        edge = .16;
        finish.x = 14.0;
    } else if (part == 1.0 && all(id == uint3(29,31,35)) && (joint == 3.0 || joint == 2.0)) {
        // The rigid guard and rear hugger share a source color with wiring
        // and small trim. Use their assembly tags, never a cut across a face.
        bool guard = joint == 3.0;
        // Satin return on the upright flanges. The underside keeps the
        // deep graphite value even at a low camera angle or in full sun.
        float flange = smoothstep(.22,.89,abs(n.x));
        color = guard ? lerp(float3(.169,.179,.201), float3(.275,.297,.324), flange)
                      : float3(.153,.166,.184);
        gloss = guard ? .052 + .064*flange : .055;
        edge = guard ? .25 + .08*flange : .21;
        finish = guard ? float4(39.0,.41,0.0,.14) : float4(24.0,.08,0.0,.09);
    } else if (all(id == uint3(29,31,35)) || all(id == uint3(20,19,26)) ||
               all(id == uint3(47,50,56))) {
        // Satin molded trim, electronics and the belt guard. These share
        // the case profile but have less clear reflection than painted ABS.
        color = id.r == 47 ? float3(.194,.206,.226) : float3(.121,.129,.149);
        gloss = .042;
        edge = .215;
        finish.x = 28.0;
    } else if (all(id == uint3(102,103,116)) || all(id == uint3(80,84,92))) {
        bool caliper = id.r == 80;
        color = caliper ? float3(.386,.406,.445) : float3(.345,.363,.402);
        gloss = caliper ? .123 : .091;
        edge = .24;
        finish = float4(caliper ? 57.0 : 38.0,.68,0.0,.12);
    } else if (all(id == uint3(196,172,147))) {
        // The Ultra motor cover shares this material on the opposite side.
        color = float3(.719,.599,.41);
        gloss = .146;
        finish = float4(71.0,.91,0.0,.13);
        bool light = normalY.w > -1.5;
        float side = abs(p.x + (light ? .058 : .064));
        bool outer = abs(side - .006) < .0001;
        if (part == 1.0 && normalY.w < 0.0 && p.z < -.087 &&
            (outer || abs(side - .00435) < .0001)) {
            // Modelled links alternate 8.7 and 12 mm widths. The outer
            // plates overlap the inner ones. Tint both, pin only the former.
            color = outer ? float3(.486,.356,.207) : float3(.325,.270,.218);
            gloss = .107;
            // rear_joints supplies one centre weight for the entire plate.
            // Only the straight spans have a unique centre from that weight.
            // The tight wraps retain the alternating finishes without pins.
            if (outer && joint > .01 && joint < .92) {
                bool upper = p.y > (light ? .432 : .468) - .14 * joint;
                float2 span = light
                    ? (upper ? float2(.10295,.47291) : float2(.38348,.44858))
                    : (upper ? float2(.11105,.52014) : float2(.43944,.50435));
                float z = light ? lerp(-.122,-.6275,joint) : lerp(-.166,-.690,joint);
                float2 delta = (p.yz - float2(span.x * z + span.y,z)) / (light ? .015002 : .016656);
                float2 axis = normalize(float2(span.x,1.0));
                position = dot(delta,axis);
                material = dot(delta,float2(axis.y,-axis.x)) - 1.0;
            }
        }
    } else if (all(id == uint3(255,122,26))) {
        color = float3(.835,.302,.061);
        gloss = .068;
        finish = float4(36.0,.16,0.0,.1);
    } else if (all(id == uint3(175,180,186)) || all(id == uint3(218,221,226))) {
        float machined = id.r == 218 ? 1.0 : 0.0;
        color = lerp(float3(.648,.68,.706), float3(.816,.839,.874), machined);
        gloss = .151 + .111 * machined;
        finish.xy = float2(67.0 + 66.0 * machined,.95);
    } else if (all(id == uint3(11,20,24)) || all(id == uint3(81,86,103))) {
        bool glass = id.r == 11;
        color = glass ? float3(.053,.108,.136) : float3(.231,.259,.325);
        gloss = glass ? .184 : .134;
        edge = .35;
        finish = float4(125.0,.19,0.0,.78);
    } else if (beeLamps > .5 && part == 2.0 && abs(p.x) < .085 &&
               (all(id == uint3(141,183,213)) || all(id == uint3(240,255,255)) ||
                (all(id == uint3(255,255,255)) && p.z > .10))) {
        // Both new packs have a blue diffuser. The Ultra also has two
        // separate LED cells. The older white instruments face the rider.
        bool diffuser = id.r == 141;
        bool upper = jitterAndReverse.w > 0.0;
        float facing = saturate(dot(eyeAndWhite.xyz, normalize(normalZ.xyz)));
        float fill = diffuser ? (upper ? .95 : 1.55) : 2.9;
        color = diffuser ? float3(.78,.91,1.) : float3(.938,.984,1.);
        gloss = .168;
        finish = float4(128.,.04,fill * (.45 + .55*facing*facing),.76);
    } else if (beeLamps > .5 && part == 1.0 && all(id == uint3(255,48,48)) &&
               p.z < -.25 && p.y > .69) {
        // Preserve the shape of the actual rear lens, including the
        // short Light Bee tail. No screen-space glow through the rider.
        float facing = saturate(-dot(eyeAndWhite.xyz, normalize(normalZ.xyz)));
        float fill = beeLamps > 1.5 ? 3.15 : .38;
        color = float3(.97,.085,.053);
        gloss = .106;
        finish = float4(103.,.02,fill * (.61 + .39*facing),.58);
    } else if (all(id == uint3(255,255,255)) || all(id == uint3(255,48,48)) ||
               all(id == uint3(253,128,11))) {
        // Parked lenses, instruments and passive amber reflectors.
        color = id.g == 255 ? float3(.849,.914,.963) :
                (id.g == 48 ? float3(.739,.044,.076) : float3(.91,.397,.036));
        gloss = .155;
        edge = .23;
        finish = float4(115.0,.05,id.g == 255 ? .123 : .071,.68);
    } else if (all(id == uint3(38,39,49))) {
        // Ultra fork tubes share an ID with the hand guards and plastics.
        // Identify their sloped centreline before any suspension motion.
        bool onyx = part > 1.5 && jitterAndReverse.w > 0.0 &&
                    abs(abs(p.x)-.095) < .029 && abs(p.z + .445*p.y - .037) < .031;
        color = signaturePaint ? float3(.105,.116,.165) : float3(.145,.161,.197);
        if (onyx) color = float3(.197,.215,.263);
        gloss = onyx ? .194 : .074;
        edge = .29;
        finish = onyx ? float4(112.0,.82,0.0,.34) : float4(49.0,.12,0.0,.49);
    } else if (all(id == uint3(68,69,81))) {
        color = signaturePaint ? float3(.17,.19,.285) : float3(.282,.302,.345);
        gloss = .087;
        edge = .28;
        finish = float4(48.0,.59,0.0,.22);
    } else if (all(id == uint3(230,232,236))) {
        // Ceramic ink on the Light's swingarm. Keep the transfer satin.
        color = float3(.863,.871,.882);
        gloss = .054;
        finish = float4(46.0,0.0,0.0,.20);
    } else if (all(id == uint3(246,246,248))) {
        color = signaturePaint ? float3(.13,.105,.235) : float3(.896,.895,.883);
        material = signaturePaint ? 1.0 : 0.0;
        gloss = .104;
        finish = float4(83.0,.11,0.0,.55);
    } else if (id.r == 255 && id.g == 232 && (id.b == 26 || id.b == 27)) {
        // Match the studio's voltage yellow. The gold fork is a separate alloy.
        color = signaturePaint ? float3(.135,.765,.76) : float3(1.0,.863,.090);
        // Reserve the fine graphite double cut for the actual fairing.
        // The harness, light brackets and fork guards use the same yellow.
        material = signaturePaint ? 2.0 : (part < 1.5 && id.b == 27 ? 3.0 : 0.0);
        gloss = .075;
        finish = float4(76.0,.055,0.0,.52);
    }
    // The battery sits under the top rail and between two frame spars.
    // Roll off sky pickup toward the motor without a seam across the
    // upper covers. Leave the ink and lenses alone.
    if (part == 1.0 && (all(id == uint3(38,39,49)) || all(id == uint3(68,69,81)))) {
        float exposed = smoothstep(.31,.82,p.y);
        color *= lerp(.91,1.08,exposed);
        gloss *= lerp(.82,1.12,exposed);
    }
    // Local coordinates keep both sides registered through steering and lean.
    return float4(position, material, gloss, edge);
}

// The host gives a unit vector from each part's pivot to the eye.
// Recover its reciprocal distance from clip W and the local gradient
// of W. Varying the eye across a panel lets reflections travel across
// it, including at close range. No inverse projection or extra constants.
float3 surfaceEye(float3 p) {
    float3 x = normalX.xyz, y = normalY.xyz, z = normalZ.xyz;
    float3 forward = x * toClip[0].w + y * toClip[1].w + z * toClip[2].w;
    float3 a = cross(y,z);
    float det = dot(x,a);
    if (abs(det) < 1e-5 || toClip[3].w < .05) return eyeAndWhite.xyz;
    float3 delta = p.x * a + p.y * cross(z,x) + p.z * cross(x,y);
    float invDistance = -dot(eyeAndWhite.xyz,forward) / toClip[3].w;
    return eyeAndWhite.xyz - delta * (invDistance / det);
}

// Twin skid shoes ride on parallel links under the fixed jet cases.
// These IDs and chassis-space hinge positions match deck/wings.rs.
// Rotate each link about its own pivot while the shoe stays level.
void foldSkids(inout float3 p, inout float3 n, uint3 id) {
    float s = normalX.w, c = normalY.w;
    bool fore = all(id == uint3(147,158,178));
    bool aft = all(id == uint3(127,138,158));
    if (fore || aft) {
        float2 pivot = float2(.072, fore ? -.224 : -.392);
        float2 link = p.yz - pivot;
        p.yz = pivot + float2(c * link.x + s * link.y, c * link.y - s * link.x);
        n.yz = float2(c * n.y + s * n.z, c * n.z - s * n.y);
    } else if (all(id == uint3(52,53,66))) {
        p.yz += .206 * float2(-s, 1.0 - c);
    }
}

// The Boomazoom and FAN-E share draw 12. Only the tail plume sets
// normalX.w on that draw and carries distance down the jet in COLOR.r.
bool turbineExhaust() {
    return normalZ.w == 12.0 && normalX.w > 0.5;
}

float4 curlExhaust(inout float3 p, float3 n, float tail) {
    float side = sign(p.x);
    float clockPhase = normalY.w;
    float flow = 17.0 * clockPhase + 1.1 * side;
    float ripple = sin(flow - 18.0 * tail);
    float sway = sin(11.0 * clockPhase + 2.0 * side - 5.0 * tail);
    float roll = sin(23.0 * clockPhase - side - 8.0 * tail);
    // Keep the throat fixed. Leave enough room within the original bounds
    // for each plume to bend and shorten independently at the free end.
    p.xy += tail * tail * (.010 * float2(sway,roll) + .003 * ripple * n.xy);
    p.z *= 1.0 - tail * (.09 + .05 * sin(flow) + .030 * sin(9.0 * clockPhase - side));
    return float4(tail,flow,ripple,sway);
}

Varyings projectBike(float3 objectPos : POSITION, float3 n : NORMAL, float4 tint : COLOR, float joint : TRAVEL,
                     uint vertexID : SV_VertexID, uint instanceID : SV_InstanceID) {
    Varyings v;
    v.lightSpace = 0.0;
    v.finish = float4(42.0,0.0,0.0,0.0);
    v.toEye = eyeAndWhite.xyz;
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
    bool arctic = normalZ.w > 28.5;
    bool ember = normalZ.w > 20.5 && !arctic;
    bool integrated = normalZ.w > 12.5;
    float base = arctic ? 28.0 : (ember ? 20.0 : 12.0);
    bool afterDark = normalZ.w > base + 4.5;
    float part = integrated ? normalZ.w - base - (afterDark ? 4.0 : 0.0)
                       : (normalZ.w > 4.5 ? normalZ.w - 4.0 : normalZ.w);
    float r = 0.0;
    bool genericRim = normalZ.w == 0.0 && normalX.w != 0.0 && normalY.w > 0.0;
    if ((integrated || normalZ.w < 8.5) && (part > 2.5 || genericRim)) {
        r = length(objectPos.yz);
        float2 band = arctic ? (part == 3.0 ? float2(.248,.278) : float2(.214,.244))
                            : ember ? (part == 3.0 ? float2(.248,.278) : float2(.222,.253))
                            : integrated ? (part == 3.0 ? float2(.212,.238) : float2(.190,.216))
                            : float2(.222,.248);
        fitRim(objectPos, n, r, band);
    }
    v.paint = float4(0.0, 0.0, .18, 1.0);
    if (arctic && part > 2.5) {
        v.paint = finishBike(objectPos, n, r, part, joint, tint.rgb, v.finish);
    } else if (arctic) {
        // Use the actual rubber, graphics and fork IDs. Keep the display and
        // champagne anodizing independent of the alternate panel colors.
        uint3 id = (uint3)round(tint.rgb * 255.0);
        bool flash = all(id == uint3(239,23,54)) || all(id == uint3(229,9,56));
        bool coil = all(id == uint3(197,22,46));
        bool panel = all(id == uint3(38,42,50)) || all(id == uint3(51,56,65));
        bool blade = all(id == uint3(23,26,33)) || all(id == uint3(18,21,27));
        bool alloy = all(id == uint3(229,169,85)) || all(id == uint3(187,119,56))
                  || all(id == uint3(119,127,132)) || all(id == uint3(193,198,199))
                  || all(id == uint3(196,172,147)) || all(id == uint3(36,40,45));
        bool rubber = all(id == uint3(17,17,17)) || all(id == uint3(27,29,32));
        bool lcd = part == 2.0 && (all(id == uint3(75,205,103)) || all(id == uint3(190,232,235)));
        if (afterDark && flash) tint.rgb = float3(.19,.94,.98);
        if (afterDark && coil) tint.rgb = float3(.65,.33,.96);
        if (afterDark && panel) tint.rgb *= float3(.92,.71,1.65);
        bool paint = panel || blade || flash || coil;
        v.paint.zw = rubber ? float2(.022,.12) : (paint ? float2(.23,.53) : float2(.10,.32));
        v.finish = alloy ? float4(82.,.79,0.,.28) : (rubber ? float4(13.,0.,0.,.01) :
            (lcd ? float4(64.,0.,.40,.24) : float4(57.,.11,0.,paint ? .46 : .15)));
    } else if (ember) {
        // The second palette turns the scarlet body into deep blue with
        // an ice flash. Keep plate numbers and both rotor finishes intact.
        uint3 id = (uint3)round(tint.rgb * 255.0);
        bool red = all(id == uint3(235,22,36));
        bool heat = all(id == uint3(255,55,48));
        bool darkRed = all(id == uint3(154,16,33));
        bool enamel = red || heat || darkRed || all(id == uint3(248,245,236));
        if (afterDark && red) tint.rgb = float3(.056,.292,.79);
        if (afterDark && heat) tint.rgb = float3(.18,.87,.99);
        if (afterDark && darkRed) tint.rgb = float3(.055,.106,.285);
        bool alloy = all(id == uint3(197,206,209)) || all(id == uint3(147,150,152))
                  || all(id == uint3(206,147,81)) || all(id == uint3(233,191,116))
                  || all(id == uint3(135,145,155)) || all(id == uint3(82,91,99));
        bool matte = all(id == uint3(40,40,42)) || all(id == uint3(53,52,55))
                  || all(id == uint3(28,30,34)) || all(id == uint3(52,54,57));
        // The production instrument uses a brighter phosphor than the
        // prototype. Restrict emission to the steering-mounted display.
        bool screen = part == 2.0 && (all(id == uint3(82,255,222)) || all(id == uint3(69,223,190)));
        v.paint.zw = matte ? float2(.023,.13) : (enamel ? float2(.34,.63) : float2(.16,.36));
        v.finish = alloy ? float4(81.,.72,0.,.25) :
            (matte ? float4(14.,0.,0.,.012) :
            (screen ? float4(70.,0.,.42,.22) : float4(61.,.10,0.,.26)));
    } else if (integrated) {
        // Authored sRGB IDs. Keep the ivory plate, 72 and machined edges
        // neutral as the second livery shifts the panels to ultraviolet.
        uint3 id = (uint3)round(tint.rgb * 255.0);
        bool shell = all(id == uint3(8,96,94)) || all(id == uint3(18,148,138))
                  || all(id == uint3(7,59,65));
        bool slash = all(id == uint3(255,99,30));
        if (afterDark && shell) tint.rgb = tint.g * float3(.93,.52,1.70);
        if (afterDark && slash) tint.rgb = float3(.24,.95,.80);
        bool metal = all(id == uint3(115,125,130)) || all(id == uint3(174,185,187))
                  || all(id == uint3(147,155,159)) || all(id == uint3(181,134,70));
        bool rubber = all(id == uint3(40,40,42)) || all(id == uint3(49,49,51))
                   || all(id == uint3(33,36,42)) || all(id == uint3(37,39,44));
        v.paint.zw = rubber ? float2(.024,.14) :
            (shell || slash ? float2(.29,.62) : float2(.13,.33));
        bool lamp = all(id == uint3(191,255,255)) || all(id == uint3(246,52,43));
        v.finish = metal ? float4(73.,.62,0.,.25) :
            (rubber ? float4(15.,0.,0.,.01) :
            (lamp ? float4(72.,0.,.82,.41) : float4(53.,0.,0.,.22)));
    } else if (normalZ.w == 9.0 && normalY.w > 0.0) {
        uint3 id = (uint3)round(tint.rgb * 255.0);
        foldSkids(objectPos, n, id);
        bool stripLight = all(id == uint3(80,230,228));
        v.paint.zw = float2(.21,.49);
        v.finish = stripLight ? float4(70.,0.,.64,.34) : float4(51.,.46,0.,.19);
    } else if ((normalZ.w == 10.0 || normalZ.w == 11.0) && normalX.w == 1.0) {
        // Both exposed wing surfaces and their tips share the same finish.
        uint3 id = (uint3)round(tint.rgb * 255.0);
        bool lamp = all(id == uint3(80,230,228)) || all(id == uint3(255,55,85));
        bool lip = all(id == uint3(170,181,195));
        v.paint.zw = float2(.22,.53);
        v.finish = lamp ? float4(70.,0.,.83,.45) :
            (lip ? float4(76.,.72,0.,.32) : float4(52.,.18,0.,.25));
    } else if (normalZ.w > 8.5) {
        // FAN-E: satin alloy, matte traction pad, raised heels and narrow
        // diffusers. Only the diffusers keep their colour at night.
        bool pad = normalZ.w == 10.0;
        bool lamp = normalZ.w == 12.0;
        v.paint.zw = pad ? float2(.045,.29) : float2(.21,.49);
        v.finish = pad ? float4(22.,0.,0.,.02) :
            (lamp ? float4(70.,0.,.74,.44) : float4(51.,.46,0.,.19));
        if (turbineExhaust()) v.paint = curlExhaust(objectPos,n,tint.r);
    } else if (normalZ.w > 0.5)
        v.paint = finishBike(objectPos, n, r, part, joint, tint.rgb, v.finish);
    // The Volta and Ember wheels share a mould but have different tire
    // dimensions. Keep both witness rings referenced to the original bead
    // through a rim change. Warm only the caps of the exposed blocks.
    if (integrated && !arctic && part > 2.5 && r > .19) {
        uint3 wheelID = (uint3)round(tint.rgb * 255.0);
        bool sidewall = all(wheelID == uint3(40,40,42));
        bool block = all(wheelID == uint3(53,52,55)) || all(wheelID == uint3(49,49,51));
        if (sidewall || block) {
            float bead = ember ? (part == 3.0 ? .263 : .237) : (part == 3.0 ? .225 : .203);
            float outer = ember ? (part == 3.0 ? .347 : .340) : (part == 3.0 ? .297 : .291);
            float h = (r - bead) / (outer - bead);
            float shoulder = smoothstep(.04,.26,h) * (1.0-smoothstep(.49,.80,h));
            float cap = smoothstep(.78,.98,h) * smoothstep(.24,.82,abs(dot(n.yz,normalize(objectPos.yz))));
            tint.rgb *= .81 + .19 * shoulder + cap * float3(.31,.23,.13);
            v.paint = float4((h-.13)*2.4,5.0,.015 + .035*shoulder,.115 + .10*shoulder);
            v.finish.x = 11.0 + 10.0*shoulder;
        }
    }
    // The road cuts off the lower tread's view of the sky. Measure
    // height in the current wheel basis so this stays under the tire
    // through bank, steering and spin. Leave the geometry untouched.
    if ((integrated || normalZ.w < 8.5) && part > 2.5 &&
        v.paint.y == 5.0 && jitterAndReverse.w > .28) {
        float2 vertical = float2(normalY.z,normalZ.z);
        float lift = jitterAndReverse.w * length(vertical)
                   + dot(objectPos.yz,vertical) + objectPos.x * normalX.z;
        float shadow = 1.0 - smoothstep(.002,.093,lift);
        tint.rgb *= 1.0 - .20 * shadow;
        v.paint.zw *= 1.0 - .70 * shadow;
        v.finish.w *= 1.0 - .60 * shadow;
    }
    if (part == 1.0 && normalY.w < 0.0) {
        if (integrated) fitShell(objectPos, n, joint, ember, arctic);
        else fitRider(objectPos, n, v.paint.y == 4.0, joint);
    }
    // Grip lift is optional. All matched steering assemblies still need
    // crown compensation, including Volta with its zero static lift.
    if (part == 2.0 && normalY.w > 0.0) {
        if (jitterAndReverse.w != 0.0) fitBars(objectPos, n);
        if (normalX.w != 0.0 || gripReach != 0.0) trimGrips(objectPos, n);
        stabilizeControls(objectPos, n);
        if (joint == 4.0) clearFrontTire(objectPos, n);
    }
    if (normalZ.w > .5) v.toEye = surfaceEye(objectPos);
    float4 fitted = float4(objectPos, 1.0);
    v.lightSpace = float3(dot(shadowRect,fitted),dot(frontFoot,fitted),dot(rearFoot,fitted));
    v.clipPos = mul(float4(objectPos, 1.0), toClip);
    // Our D32 is always reverse-Z. Preserve the scene's actual convention
    // separately so the comparison also works with forward-Z guides.
    if (jitterAndReverse.z < 0.5)
        v.clipPos.z = v.clipPos.w - v.clipPos.z;
    v.n = n.x * normalX.xyz + n.y * normalY.xyz + n.z * normalZ.xyz;
    v.tint = tint;
    return v;
}

// The same fitted geometry, seen along the light rays. MAX blending merges
// both sides of the chassis, spokes and overlapping forks without stacking.
float2 castBike(Varyings v) : SV_Target {
    clip(v.tint.a - .5);
    return float2(1.0, saturate(v.clipPos.z - .125) * 1.2);
}

float3 speedStripes(float3 color, float2 paint, float footprint) {
    // Three oblique cuts in the fairing, with a finer sunset pinstripe.
    // Fade the pattern away before it becomes subpixel noise in motion.
    float aa = clamp(footprint * .5, .001, .06);
    float phase = frac(paint.x);
    if (paint.y > 4.5) {
        // Two moulded witness rings close to the bead. Radius does not
        // depend on wheel rotation. Dissolve subpixel rings in the chase view.
        float2 ridges = 1.0 - smoothstep(.04-aa,.046+aa,abs(paint.x-float2(.27,.56)));
        return color * (1.0 + (.16*ridges.x - .13*ridges.y) * (1.0-smoothstep(.10,.34,footprint)));
    }
    if (paint.y > 3.5) {
        // Shallow transverse saddle ribs. Fade them to the average value
        // before the chase camera can turn the grooves into a moire.
        float groove = 1.0 - smoothstep(.063-aa,.063+aa,abs(phase-.49));
        float ridge = 1.0 - smoothstep(.072-aa,.072+aa,abs(phase-.645));
        return color * (1.0 + (.16*ridge - .20*groove) * (1.0-smoothstep(.15,.4,footprint)));
    }
    if (paint.y > 2.5) {
        // One pair on the rear flank, never tiled across the plastics.
        float2 dist = abs(paint.x - float2(-2.51,-2.34));
        float2 cut = 1.0 - smoothstep(float2(.066,.021) - aa,float2(.066,.021) + aa,dist);
        float mask = max(cut.x,cut.y) * (1.0 - smoothstep(.042,.15,footprint));
        return lerp(color,float3(.102,.114,.14),mask);
    }
    float3 widths = float3(.122,.064,.024);
    float3 bands = 1.0 - smoothstep(widths - aa, widths + aa, abs(phase - float3(.22,.46,.60)));
    float3 first = paint.y > 1.5 ? float3(.13,.105,.235) : float3(.135,.765,.76);
    float3 coated = lerp(color, first, bands.x);
    coated = lerp(coated, float3(.92,.17,.455), bands.y);
    coated = lerp(coated, float3(.945,.645,.285), bands.z);
    return lerp(coated, color, smoothstep(.05, .17, footprint));
}

// Mutually exclusive intervals of the existing paint pair. Filter in
// unfitted local space so suspension and rim options cannot slide the detail.
float3 driveFinish(float3 color, float2 uv, float width) {
    if (uv.y < -1.5) {
        float radius = length(uv + float2(0.0,3.0));
        float aa = clamp(.5 * width,.001,.08);
        float root = smoothstep(.86-aa,.893+aa,radius);
        float tip = smoothstep(.920-aa,.948+aa,radius);
        float groove = 1.0-smoothstep(.008-aa,.012+aa,abs(radius-.804));
        float3 alloy = lerp(color,float3(.417,.319,.236),root);
        alloy = lerp(alloy,float3(.801,.708,.562),tip);
        alloy *= 1.0 - .26 * groove * (1.0-smoothstep(.012,.040,width));
        return lerp(alloy,color,smoothstep(.042,.106,width));
    }
    // Each pin sits at half a link pitch. Dissolve the head and its
    // darker bushing together once a whole link is only a few pixels wide.
    float dist = length(float2(abs(uv.x)-.5,uv.y+1.0));
    float aa = clamp(.5*width,.005,.16);
    float collar = 1.0-smoothstep(.161-aa,.178+aa,dist);
    float head = 1.0-smoothstep(.100-aa,.119+aa,dist);
    float3 rivet = lerp(color,float3(.172,.156,.141),collar);
    rivet = lerp(rivet,float3(.925,.736,.438),head);
    return lerp(rivet,color,smoothstep(.10,.32,width));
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
    // Preserve the positive screen direction for sub-texel reconstruction.
    if (!roadStep(t - axis, p, delta)) return false;
    delta = -delta;
    return true;
}

// Tone-mapped street values, measured against the native rider shadow on
// pale concrete. Keep the slope positive through the SDR shade transition.
static const float sdrShadeFloor = 0.292;
static const float sdrShadeRamp = 0.680;
static const float sdrSunOpacity = 0.630;

// Darken the actual receiver gently in shade and more in bright areas.
// One local display read, only for an accepted patch. A copy-only target
// retains the neutral exposure and never reads the null color descriptor.
float2 roadExposure(float2 screen) {
    [branch] if (meter.z == 0.0) return float2(1.0,0.0);
    float3 road = sceneColor.Load(int3(int2(screen), 0)).rgb;
    float gray = dot(road, float3(.23,.67,.10));
    float bright = eyeAndWhite.w > 0.0 ? smoothstep(.11,.44,gray) : smoothstep(.035,.42,gray);
    // Ambient remains in shade. Use a separate, higher threshold for
    // direct sun to avoid layering a second cast over the rider's.
    // In SDR, scale by the share of the pixel above the shade floor.
    float direct = eyeAndWhite.w > 0.0 ? smoothstep(.17,.43,gray)
                                      : saturate((gray-sdrShadeFloor) / max(sdrShadeRamp*gray,.001));
    return float2(lerp(.63,1.06,bright),direct);
}

// Short-range ambient occlusion, in metres on the grade-corrected plane.
// The lower cover is broad at the motor. The arm tapers toward the back
// wheel and leaves the open space ahead of the battery comparatively clear.
float underbodyContact(float2 p, float edge) {
    float2 cover = eyeAndWhite.xy;
    float2 arm = float2(eyeAndWhite.z, jitterAndReverse.w);
    float2 axis = cover - arm;
    float invLength = rsqrt(max(dot(axis,axis), .01));
    float reach = dot(axis,axis) * invLength;
    axis *= invLength;
    float2 delta = p - cover;
    float across = dot(delta, float2(axis.y,-axis.x));
    float along = dot(delta, axis);
    // Rounded casing and swingarm silhouettes share a soft falloff.
    float2 casing = float2(across, max(abs(along) - .090, 0.0));
    float2 beam = float2(across, along + clamp(-along, .115, reach));
    float nearCase = saturate(1.0 - dot(casing,casing) * 21.0);
    float nearArm = saturate(1.0 - dot(beam,beam) * 42.0);
    float taper = saturate(-along * invLength);
    float dense = max(.82 * nearCase * nearCase, (.64 - .24 * taper) * nearArm * nearArm);
    float spread = saturate(1.0 - dot(casing,casing) * 6.8);
    // Fade the footprint before the edge of the conservative raster bounds.
    return (.44 * spread * spread + dense + .19 * edge * edge) * smoothstep(0.0,.30,edge);
}

float tireDensity(float2 ellipse) {
    float feather = saturate(1.0 - dot(ellipse,ellipse));
    float2 inner = float2(ellipse.x * 2.0, max(abs(ellipse.y) - .090, 0.0) * 3.05);
    float core = saturate(1.0 - dot(inner, inner));
    float soft = feather * feather * (2.0 - feather);
    return .65 * soft + .44 * core * core;
}

float tireAt(float2 p, float4 foot) {
    float2 d = p - foot.xy;
    float2 local = float2(dot(d,foot.zw), dot(d,float2(-foot.w,foot.z)));
    return tireDensity(local / float2(.145,.275));
}

// Estimate the local caster height, then soften the silhouette. The side
// stand and tire stay crisp while the bars cast a wider penumbra. Sample
// explicitly at LOD zero because nearby non-road fragments exit early.
float directionalCoverage(float3 p) {
    // The map is on the grade plane, but the measured receiver can be
    // on a bank. Follow the light ray from the actual surface back to
    // the map. Its centre is the projected offset at 0.75 m height.
    float2 uv = (p.xy + shadowRect.xy * (p.z / .75 - 1.0)) * shadowRect.zw + .5;
    float2 edge = min(uv,1.0-uv);
    if (any(edge <= 0.0)) return 0.0;
    float texel = 1.0 / 256.0;
    float2 a = float2(.64, .64) * texel;
    float2 b = float2(-a.x,a.y);
    float2 core = (bikeMask.SampleLevel(maskFilter, uv+a, 0) + bikeMask.SampleLevel(maskFilter, uv-a, 0)
                 + bikeMask.SampleLevel(maskFilter, uv+b, 0) + bikeMask.SampleLevel(maskFilter, uv-b, 0)) * .25;
    float height = saturate(core.y / max(.025,core.x));
    // Use a small outer footprint even just outside the hard silhouette.
    float2 r = max(.75 * texel, shadowRect.zw * (.007 + .017 * height));
    float2 x = float2(r.x,.27*r.y), y = float2(-.27*r.x,r.y);
    float halo = (bikeMask.SampleLevel(maskFilter,uv+x,0).x + bikeMask.SampleLevel(maskFilter,uv-x,0).x
                + bikeMask.SampleLevel(maskFilter,uv+y,0).x + bikeMask.SampleLevel(maskFilter,uv-y,0).x) * .25;
    return lerp(core.x,halo,.45) * smoothstep(0.0,.04,min(edge.x,edge.y));
}

float tireContact(float2 screen, out float skyFill) {
    skyFill = 0.0;
    float2 guide = screen * scaleAndMax.xy + jitterAndReverse.xy;
    int2 t = (int2)floor(guide);
    float3 p, dx, dy;
    if (!roadPoint(t, p)) return 0.0;
    float2 ellipse = p.xy * normalY.zw;
    bool paired = normalZ.w < -2.5;
    if (!paired && dot(ellipse,ellipse) > 1.10) return 0.0;
    // Test actual guide texels, not screen derivatives. Upscaling can
    // otherwise give adjacent pixels identical depths and a zero normal.
    if (!roadAxis(t, int2(1,0), p, dx)) return 0.0;
    if (!roadAxis(t, int2(0,1), p, dy)) return 0.0;
    float3 surface = cross(dx, dy);
    float area2 = dot(surface, surface);
    if (!(area2 > 1e-14 && surface.z * surface.z > .8 * area2)) return 0.0;
    // Multiple upscaled display pixels can share one jittered depth texel.
    // Reconstruct the receiver at each pixel from the two accepted steps.
    // This keeps the tire edge from snapping to the lower-resolution grid.
    float2 within = guide - (float2(t) + .5);
    p += dx * within.x + dy * within.y;
    ellipse = p.xy * normalY.zw;
    float feather = saturate(1.0 - dot(ellipse, ellipse));
    if ((!paired && feather <= 0.0) || abs(p.z) >= normalZ.z) return 0.0;
    float gap = 1.0 - smoothstep(.024, min(.060,normalZ.z), abs(p.z));
    float2 exposure = roadExposure(screen);
    // During a small lift, use only the current sun and posed mesh.
    // Fade as the road recedes. Reject raised surfaces sooner, and
    // never invent tire or underbody contact without wheel support.
    [branch] if (normalZ.w < -4.5) {
        float nearby = (1.0 - smoothstep(.050, normalZ.z, abs(p.z)))
                     * (1.0 - smoothstep(.035, .070, p.z));
        float direct = sun.w * exposure.y * nearby * (eyeAndWhite.w > 0.0 ? .150 : sdrSunOpacity);
        if (direct <= .001) return 0.0;
        float shade = direct * directionalCoverage(p);
        if (eyeAndWhite.w <= 0.0) skyFill = shade;
        return shade;
    }
    float density = normalZ.x * gap * exposure.x;
    [branch] if (paired) {
        float body = density * underbodyContact(p.xy,feather);
        float tire = max(tireAt(p.xy,frontFoot),tireAt(p.xy,rearFoot));
        float tireAO = tire * gap * exposure.x * (eyeAndWhite.w > 0.0 ? .125 : .425);
        float ambient = max(body,tireAO);
        [branch] if (normalZ.w < -3.5) return ambient;
        // A 5% crossfall is already 10 cm off the tire plane two metres
        // out. Widen only the direct receiver away from the known
        // supports. Keep contact small and preserve the depth checks.
        float bank = min(.080,.058 * abs(p.x) + .025 * max(abs(p.y)-.65,0.0));
        float receiver = 1.0 - smoothstep(.040+bank, min(normalZ.z,.080+bank), abs(p.z));
        float opacity = sun.w * exposure.y * receiver * (eyeAndWhite.w > 0.0 ? .150 : sdrSunOpacity);
        if (opacity <= .001) return ambient;
        float solar = opacity * directionalCoverage(p);
        float shaded = max(ambient,solar);
        if (eyeAndWhite.w > 0.0) return shaded;
        // In full sun the cast alone can exceed peak tire occlusion,
        // erasing the darker contact core. Restore part of their overlap
        // on the remaining SDR light without thickening the silhouette.
        // Stop the contact core just below 68% even in bright sunlight.
        // The peak tire density is under .50. This leaves a smooth ramp
        // at the tread and a small cool sky return on the open pavement.
        const float tireOverlap = 0.65;
        const float maxContact = 0.68;
        float gain = min((1.0 - shaded) * tireOverlap, 2.0 * (maxContact - shaded));
        skyFill = solar * (1.0 - tireAO);
        return shaded + gain * min(tireAO,solar);
    }
    if (normalZ.w < -1.5) {
        return density * underbodyContact(p.xy, feather);
    }
    return density * tireDensity(ellipse);
}

// Meter a broad patch of the original, pre-UI scene around the two hubs.
// Twelve coherent reads shared by the whole draw. Use display values as
// a bounded exposure cue, never as linear light or as a decal. Exclude
// the middle column (rider), and limit any one headlight's influence.
float3 streetLight(float screenX, out float3 bounce, out float day) {
    bounce = 0.0;
    day = 1.0;
    if (meter.z == 0.0) return 1.0;
    float3 samples = 0.0;
    float3 leftSum = 0.0, leftPeak = 0.0, rightPeak = 0.0, low = 1.0;
    // The color texture is display-sized. Bilinear sampling keeps a
    // subpixel camera movement from switching all 12 taps at once.
    float2 pixel = scaleAndMax.xy / (scaleAndMax.zw + 1.0);
    float3 top = 0.0, bottom = 0.0;
    [unroll] for (int i = 0; i < 12; ++i) {
        int col = i % 4;
        float2 offset = float2(col < 2 ? col - 2 : col - 1, i / 4 - 1);
        float3 rgb = sceneColor.SampleLevel(maskFilter, (meter.xy + offset * meter.zw) * pixel, 0).rgb;
        float3 bounded = min(rgb, eyeAndWhite.w > 0.0 ? .55 : .63);
        samples += bounded;
        low = min(low,bounded);
        if (col < 2) {
            leftSum += bounded;
            leftPeak = max(leftPeak,bounded);
        } else {
            rightPeak = max(rightPeak,bounded);
        }
        if (i < 4) top += bounded;
        if (i >= 8) bottom += bounded;
    }
    // Trim a dark outlier as well as the headlight. A passing dark
    // jacket or pole no longer dims the whole bike in a sunlit street.
    float3 peak = max(leftPeak,rightPeak);
    float3 area = (samples - peak - low) * .1;
    float gray = dot(area, float3(.23,.67,.10));
    day = eyeAndWhite.w > 0.0 ? smoothstep(.155,.47,gray) : smoothstep(.036,.45,gray);
    float3 tint = clamp((area-gray)*.93, -.12, .12);
    // Opposite tints for reflected sky and pavement. The sum cancels
    // for a uniformly lit street, and stays bounded when a car passes.
    bounce = clamp((top-bottom)*.16, -.15, .15);
    float3 light = lerp(.046,1.09,day) * (1.0+tint);
    // A Bee can straddle a building's shadow. Compare five retained taps
    // on either side of the hubs, rejecting a bright outlier on each.
    // A broad, one-sided fade keeps the lit end and lamp emission intact.
    if ((normalZ.w < 8.5 || normalZ.w > 12.5) && eyeAndWhite.w <= 0.0 && sun.w > 0.0) {
        float3 delta = (leftSum - leftPeak) - (samples - leftSum - rightPeak);
        float bias = dot(delta, float3(.23,.67,.10)) * .2;
        float confidence = smoothstep(.11,.33,abs(bias));
        float x = (screenX - meter.x) / meter.z;
        float shade = smoothstep(0.0,1.0,bias > 0.0 ? x : -x);
        light *= 1.0 - .42 * confidence * shade * day * saturate(sun.w);
    }
    return light;
}

// Compare the surface with the highest part along its sunlight ray.
// Filter visibility instead of heights so a cable never smears a false
// blocker across a nearby open pixel. R8 height units are 0.60 per metre.
float partSunlight(float3 q, float nl) {
    [branch] if (sun.w <= 0.0 || nl <= 0.0 || q.z >= 1.0 ||
                 any(q.xy <= .002) || any(q.xy >= .998)) return 1.0;
    float2 grid = q.xy * 256.0 - .5;
    int2 t = int2(floor(grid));
    float2 blend = frac(grid);
    float4 height = float4(bikeMask.Load(int3(t,0)).y,
        bikeMask.Load(int3(t + int2(1,0),0)).y,
        bikeMask.Load(int3(t + int2(0,1),0)).y,
        bikeMask.Load(int3(t + int2(1,1),0)).y);
    // Leave clearance for neighboring texels on sloped sheets and the
    // quantized surface itself. A clear texel has no positive height.
    float bias = .012 + .025 * (1.0 - saturate(nl));
    float4 blocked = smoothstep(bias, bias + .028, height - max(q.z,0.0));
    float2 rows = lerp(blocked.xz, blocked.yw, blend.x);
    float shade = lerp(rows.x,rows.y,blend.y);
    return 1.0 - .82 * sun.w * shade * smoothstep(.0,.24,nl);
}

// Only invoked AFTER the original world-depth test. Filter the coverage
// on the exposed side of a rider or curb, never the depths themselves.
// This softens jittered edges without revealing any hidden bike pixels.
float visibleNeighbor(int2 t, float depth) {
    float z = sceneZ.Load(int3(clamp(t, int2(0,0), int2(scaleAndMax.zw)), 0));
    if (jitterAndReverse.z < .5) z = 1.0 - z;
    return (z >= 0.0 && z <= depth) ? 1.0 : 0.0;
}

// Treat the near wall as a single luminous volume. Thin its silhouette
// toward the edge and the trailing end, retaining a bright throat even
// straight down the axis in the chase camera.
float4 shadeExhaust(float4 plume, float3 n, float3 eye) {
    float power = saturate(normalX.w - 1.0);
    float boost = saturate(jitterAndReverse.w) * power;
    float facing = dot(n,eye);
    if (power <= 0.0 || facing <= 0.0) discard;
    float axial = abs(dot(normalize(normalZ.xyz),eye));
    float chord = saturate(facing + .68 * smoothstep(.58,.99,axial));
    float tail = plume.x;
    float cells = .5 + .5 * sin(21.0 * tail - plume.y + .8 * plume.w);
    float hot = smoothstep(.27,.88,chord + .09 * plume.z)
              * (1.0 - smoothstep(.08,.70 + .18 * boost,tail)) * (.74 + .26 * cells);
    float fade = 1.0 - smoothstep(.36,1.0,tail + .035 * plume.z);
    float alpha = smoothstep(.015,.59,power) * smoothstep(.0,.65,chord) * fade;
    if (alpha < .008) discard;
    float blue = saturate(1.10 - tail + .18 * plume.z);
    float3 glow = lerp(float3(.36,.038,1.1),float3(.018,.56,1.32),blue);
    float3 rgb = lerp(glow,float3(1.52,1.62,1.48),hot) * (.60 + .40 * power);
    rgb += boost * (.18 + .58 * cells) * float3(.22,.42,.61);
    float3 encoded = eyeAndWhite.w > 0.0 ? pq(rgb) : pow(saturate(rgb),1.0 / 2.2);
    return float4(encoded * alpha,alpha);
}

float4 shadeBike(Varyings v) : SV_Target {
    float2 footprint = fwidth(v.paint.xy);
    [branch] if (normalZ.w < 0.0) {
        float skyFill;
        float opacity = tireContact(v.clipPos.xy, skyFill);
        // Premultiplied in the same SDR display space as the road pass.
        // Ambient-only, tire-only and HDR passes always return zero fill.
        return float4(float3(0.0,.002,.034) * skyFill, opacity);
    }
    // Compute derivatives before the scene-depth discard. A thin curved
    // part needs a wider, dimmer highlight as it shrinks to a few pixels.
    float3 normalWidth = fwidth(v.n);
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
    if (normalZ.w > .5)
        eye = v.toEye * rsqrt(max(dot(v.toEye,v.toEye),1e-8));
    // The rider, world depth and the pods themselves still block the plume.
    [branch] if (turbineExhaust()) return shadeExhaust(v.paint,n,eye);
    if (dot(n, eye) < 0.0)
        n = -n;
    float3 key = normalize(normalZ.w > .5 ? sun.xyz : float3(-0.5, 0.3, 0.8));
    float up = saturate(n.z * .5 + .5);
    float nl = dot(key, n);
    float3 halfway = normalize(key + eye + 1e-5);
    float nh = saturate(dot(n, halfway));
    float rim = pow(1.0 - saturate(dot(n, eye)), 4.0);
    float3 paint = v.tint.rgb;
    if (v.paint.y < -.5)
        paint = driveFinish(paint,v.paint.xy,max(footprint.x,footprint.y));
    else if (v.paint.y > .5)
        paint = speedStripes(paint, v.paint.xy, footprint.x);
    float3 base = pow(saturate(paint), 2.2);
    float3 radiance;
    if (normalZ.w > .5) {
        // Baked alpha on these two opaque rigs spans roughly .75 to 1.
        // It attenuates the sky more strongly than the warm direct key.
        float ao = saturate(v.tint.a);
        float metal = saturate(v.finish.y);
        float coat = v.finish.w;
        float day;
        float3 bounce;
        float3 light = streetLight(v.clipPos.x,bounce,day);
        float3 sky = lerp(float3(.128,.108,.088),float3(.655,.746,.882),up*up);
        // A broad daylight return for vertical panels facing away from the
        // key. Keep the sidewall dark and let the exposed tread catch more.
        float skyReturn = day * (1.0 - saturate(n.z*n.z)) * (1.0 - .52*saturate(nl*1.7));
        float scatter = v.paint.y > 4.5 ? lerp(.04,.4,smoothstep(.9,1.9,v.paint.x))
                                        : saturate(.56 + metal + coat);
        sky += float3(.24,.267,.32) * (skyReturn * scatter);
        float3 keyColor = lerp(float3(.24,.26,.32),float3(.888,.804,.683),day);
        float sunshine = partSunlight(v.lightSpace, nl);
        float3 diffuse = sky * (ao * ao) + keyColor * (saturate((nl + .04) / 1.04) * ao * sunshine);
        radiance = base * diffuse * (1.0 - (.51 - .24*skyReturn) * metal);

        // Brushed spokes, machined fork tubes, painted plastics and rubber
        // have distinct highlight widths. Softening the lobe also lowers
        // its peak, so the spokes do not flash white in the chase camera.
        float variance = dot(normalWidth, normalWidth) / max(dot(v.n, v.n), .0001);
        float sharpness = rcp(1.0 + .12 * v.finish.x * min(variance, 1.0));
        // Stretch the reflection across brushed housings and fork tubes.
        // Recover the shaft axis from the inverse transpose, then
        // project onto this face. Axially viewed caps lose directionality.
        // Leave rotating parts isotropic so each revolution stays steady.
        float spread = 1.0, energy = 1.0;
        // Both palettes of every calibrated bike use four consecutive
        // part IDs. 9..12 are the separate scooter deck and lamps.
        bool bike = normalZ.w < 8.5 || normalZ.w > 12.5;
        uint slot = ((uint)normalZ.w - 1u) & 3u;
        bool frame = bike && slot == 0u;
        bool steer = bike && slot == 1u;
        if (frame || steer) {
            float3 axis = cross(normalZ.xyz, normalX.xyz);
            // -Z/Y of the measured steering axis. Light is the only Bee
            // with a negative grip adjustment. Ember and Volta share 27 degrees.
            float rake = normalZ.w > 28.5 ? .307/.602 :
                         normalZ.w > 12.5 ? .509525 : (jitterAndReverse.w < 0.0 ? .49858 : .44523);
            if (steer) axis -= rake * cross(normalX.xyz, normalY.xyz);
            axis *= rsqrt(max(dot(axis,axis),1e-8));
            float3 along = axis - n * dot(n, axis);
            float len2 = dot(along,along);
            float alignment = dot(halfway,along);
            float sweep = saturate(alignment*alignment / max(.001, len2*(1.0-nh*nh)));
            float brush = smoothstep(.36,.85,metal) * smoothstep(.05,.65,len2);
            spread -= .57 * brush * sweep;
            energy -= .29 * brush;
        }
        float spec = pow(nh, max(4.0, v.finish.x * sharpness * spread)) * (sharpness * energy);
        float3 specTint = lerp(float3(1.0,1.0,1.0), .12 + paint * 1.08, metal);
        float3 highlight = float3(1.0,.942,.875) * (spec * saturate(nl * 4.0) * (.36 + .94*day) * sunshine);

        // Weighted road, horizon and sky reflection. Narrower polished
        // surfaces pick up the cool horizon, satin finishes stay diffuse.
        float3 reflected = reflect(-eye, n);
        float skyMix = smoothstep(-.09,.43,reflected.z);
        float band = smoothstep(-.085,.15,reflected.z)*(1.0-smoothstep(.15,.39,reflected.z));
        float3 road = float3(.044,.035,.031) * (1.0-bounce);
        float3 dome = float3(.193,.248,.327) * (1.0+bounce);
        float3 environment = lerp(road,dome,skyMix);
        // A wide sky opening and a warm grazing key. Their intensity
        // drops with normal variance on thin wires and distant geometry.
        float warm = saturate(.5 + .5 * dot(reflected.xy,float2(-.86,.51)));
        float3 horizon = lerp(float3(.215,.346,.475),float3(.528,.393,.252),warm);
        environment += horizon * (band * (.15 + .85*sharpness));
        // The chase camera looks down. Polished side faces then reflect the
        // ground just below the horizon, where a uniform dark road reads flat.
        float shoulder = saturate(1.0 - abs(reflected.z + .18)*3.0);
        environment += float3(.13,.16,.22) * (shoulder*shoulder*day*(.5 + .5*sharpness));
        float3 reflection = environment * (.39 + 1.50 * metal);
        radiance += (highlight * ao + reflection * (ao * ao)) * specTint * v.paint.z;
        // Untinted dielectric top layer over enamel, pearlescent ABS
        // and glass. Keep sheen on dark rubber, without a white outline.
        float fresnel = .043 + .957 * rim;
        float3 clear = environment * (fresnel * .54) + highlight * (spec * .113);
        radiance += clear * (coat * ao);
        float3 edge = lerp(float3(.023,.019,.017),float3(.063,.083,.105),skyMix);
        radiance += edge * (rim * v.paint.w * ao);
        if (bike) {
            // Wide reflections survive where the narrow horizon disappears
            // on a dark fairing or sidewall seen from above. Roll from warm
            // road into cool sky as the view moves. The broad lobe follows
            // the existing street meter and vertex occlusion, with neither
            // sharp lines on a spinning tire nor extra scene samples.
            float opening = smoothstep(-.69,.29,reflected.z);
            float3 returnLight = lerp(float3(.081,.067,.053)*(1.0-bounce),
                                      float3(.198,.239,.288)*(1.0+bounce),opening);
            float surface = saturate(1.0 - 1.45 * max(base.r,max(base.g,base.b)));
            float visibility = day * ao * ao * (.42 + .58*sharpness);
            float gain = v.paint.z * surface * lerp(.15,1.0,up) * (1.0-.48*metal);
            radiance += returnLight * specTint * (gain * visibility);
        }
        radiance = radiance * light + base * v.finish.z;
        // Compress bright reflections before SDR or PQ encoding so small
        // highlights retain color instead of clipping to a white plate.
        float3 high = max(radiance - .55, 0.0);
        float3 mapped = min(radiance, .55) + high / (1.0 + high * 2.5);
        // Share part of the shoulder across RGB so direct sunlight keeps
        // the hue of yellow graphics and warm fork metal. Preserve gray
        // highlights and leave dim surfaces below the knee untouched.
        float peak = max(radiance.r,max(radiance.g,radiance.b));
        float mappedPeak = max(mapped.r,max(mapped.g,mapped.b));
        float chromaScale = max(mappedPeak,.55) / max(peak,.55);
        radiance = lerp(mapped,radiance * chromaScale,.60);
    } else {
        // Third-party packs without material IDs keep their original finish.
        float3 sky = lerp(float3(.24,.20,.18), float3(.72,.82,.95), up);
        radiance = base * (sky + float3(.66,.58,.51) * saturate(nl))
            + pow(nh,42.0) * v.paint.z + rim * v.paint.w * float3(.035,.051,.075);
    }
    float3 encoded = eyeAndWhite.w > 0.0 ? pq(radiance) : pow(saturate(radiance), 1.0 / 2.2);
    if ((normalZ.w > .5 && normalZ.w < 8.5) || normalZ.w > 12.5) {
        float2 d = uv - (float2(texel) + .5);
        int2 stepTo = int2(sign(d));
        float2 w = min(abs(d),.5);
        float hx = visibleNeighbor(texel + int2(stepTo.x,0), v.clipPos.z);
        float hy = visibleNeighbor(texel + int2(0,stepTo.y), v.clipPos.z);
        float diagonal = visibleNeighbor(texel + stepTo, v.clipPos.z);
        float coverage = lerp(lerp(1.0,hx,w.x), lerp(hy,diagonal,w.x), w.y);
        // Preblend against the original picture so overlapping spokes or
        // a grip and bar cannot repeatedly darken a silhouette.
        [branch] if (meter.z != 0.0 && coverage < 1.0) {
            float3 behind = sceneColor.Load(int3(int2(v.clipPos.xy),0)).rgb;
            encoded = lerp(behind,encoded,coverage);
        }
    }
    return float4(encoded, 1.0);
}
