#requires -Version 5.1
# SPDX-License-Identifier: GPL-3.0-or-later
# Dot-source after the shop and editor flow patches. Applied to staged Modmee 0.31.21 only.
function Set-ViceLifeThumbnails {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$SourceDirectory,
        [switch]$CheckOnly
    )

    $panel = Join-Path $SourceDirectory 'shopui.inc'
    $thumbs = Join-Path $SourceDirectory 'thumbs.inc'
    $shop = [IO.File]::ReadAllText($panel)
    $picture = [IO.File]::ReadAllText($thumbs)

    function Find-ViceLifeArtAnchor([string]$Body, [string]$Token) {
        $first = $Body.IndexOf($Token, [StringComparison]::Ordinal)
        if ($first -lt 0 -or $first -ne $Body.LastIndexOf($Token, [StringComparison]::Ordinal)) {
            throw "Expected one wardrobe picture anchor for $Token."
        }
        return $first
    }

    # Keep WIC loading, body/look keys, Default/None and the real capture status
    # intact. Only the last-resort emoji changes. Nothing calls into game state.
    $fn = Find-ViceLifeArtAnchor $shop 'void su_card_pic(SuDraw& d, ID2D1RenderTarget* rt, const CcRow& r, float x, float y, float sz, float s)'
    $image = Find-ViceLifeArtAnchor $shop 'else if (ID2D1Bitmap* bm = su_thumb_lk(rt, r.key, g_su_tbody, g_su_tlook))'
    $start = Find-ViceLifeArtAnchor $shop '        const bool named = su_var_cols(r.var, a, b, two);'
    $finish = Find-ViceLifeArtAnchor $shop '        d.wtext(SF_EMOJI, su_kind_glyph(r.wk), x, y + 2 * s, sz, sz - 4 * s, gc, 1);'
    $end = $shop.IndexOf(';', $finish) + 1
    $tip = 'v.keys="New pictures off   Settings > Pictures > Create preview pictures   Enter keeps a piece   Esc or F5 close";'
    $null = Find-ViceLifeArtAnchor $picture $tip
    if ($fn -ge $image -or $image -ge $start -or $start -ge $finish -or $end -le $finish -or
        ($finish - $start) -gt 2000 -or $shop.Contains('void vv_style_sketch(') -or
        !$picture.Contains('if(missing && tb_capture_blocked() && cc_is_wd(g_cc.page))')) {
        throw 'Unexpected wardrobe fallback or picture mode. Staged files left as found.'
    }

    # Add missing catalogue dyes to the shared named palette, so the little
    # selectable swatch and the matching illustration use the same colour.
    $palette = 'static const W C[] = {{"black",'
    $null = Find-ViceLifeArtAnchor $shop $palette
    $dyes = 'static const W C[] = {{"blonde",.91f,.74f,.46f},{"platinum",.95f,.92f,.84f},{"indigo",.22f,.21f,.49f},{"fuchsia",.91f,.15f,.59f},{"mocha",.51f,.31f,.21f},{"oxblood",.44f,.08f,.10f},{"merlot",.53f,.10f,.20f},{"raspberry",.80f,.13f,.41f},{"black",'
    $art = @'
// Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
// A missing picture gets a labelled sketch, never a capture of another look.
// Use the displayed variant (including a hovered swatch), not the first item in a group.
// No preview model, camera, new texture, geometry allocation, timer or render-thread I/O.
void vv_style_sketch(SuDraw& d, const CcRow& r, float x, float y, float sz, float s)
{
    const int k = r.wk;
    std::string label = r.text + " " + r.var;
    for (char& ch : label)
        if (ch >= 'A' && ch <= 'Z') ch = static_cast<char>(ch + 32);
    auto has = [&](const char* word) { return label.find(word) != std::string::npos; };

    SuCol a{}, b{};
    bool two = false;
    // The style field is authoritative. Hair dye, gel and nails often name
    // the shade in the title instead. Unknown dyes get a neutral sketch.
    const bool named = (!r.var.empty() && su_var_cols(r.var, a, b, two)) || su_var_cols(r.text, a, b, two);
    if (!named) a = b = SuCol{.73f,.77f,.88f,1};
    const SuCol ink = su_lum(a) > .48f ? SU_INK : SU_WHITE;
    const SuCol seam = su_a(ink,.66f);
    const SuCol trim = two ? b : seam;
    const SuCol bg{.081f,.086f,.179f,1};
    const SuCol paper = su_lum(a) < .35f ? SuCol{.57f,.57f,.78f,1} : SuCol{.19f,.21f,.38f,1};
    // Normalised coordinates stay inside the existing square and badge rails.
    const float u = sz / 100.f;
    auto dot = [&](float cx,float cy,float rad,SuCol c){ d.dot(x+cx*u,y+cy*u,rad*u,c); };
    auto ring = [&](float cx,float cy,float rad,float w,SuCol c){ d.ring(x+cx*u,y+cy*u,rad*u,c,w*u); };
    auto box = [&](float l,float t,float w,float h,float radius,SuCol c){
        d.round(x+l*u,y+t*u,w*u,h*u,radius*u,c);
    };
    auto line = [&](float l,float t,float ex,float ey,float w,SuCol c){
        d.line(x+l*u,y+t*u,x+ex*u,y+ey*u,c,w*u);
    };
    auto gleam = [&](float cx,float cy,float size) {
        line(cx-size,cy,cx+size,cy,1.6f,SU_WHITE);
        line(cx,cy-size,cx,cy+size,1.6f,SU_WHITE);
    };

    d.rect(x,y,sz,sz,bg);
    dot(50,45,35,paper);
    ring(50,45,36,.9f,su_a(k >= 31 ? SU_PINK : SU_TEAL,.75f));
    for (float i=0; i<3; ++i) {
        const float yy = 60.f + i*6.f;
        line(8,yy,92,yy,1.f+i*.7f,bg);
    }
    gleam(83,22,3);
    if (named) {
        dot(12,44,4.9f,SU_WHITE);
        dot(12,44,4,a);
        if (two) { dot(12,55,4.9f,SU_WHITE); dot(12,55,4,b); }
    }
    auto print = [&](float cy) {
        if (has("stripe") || has("plaid") || has("check")) {
            for (float i=-1; i<=1; ++i) {
                line(36,cy+6*i,64,cy+6*i,2,trim);
                if (!has("stripe")) line(50+7*i,cy-9,50+7*i,cy+9,2,trim);
            }
        } else if (has("floral") || has("flower")) {
            for (float j : {-1.f,1.f}) { dot(50+5*j,cy,4,trim); dot(50,cy+5*j,4,trim); }
            dot(50,cy,3,ink);
        } else if (has("leopard") || has("print") || has("camo") || has("dot")) {
            for (float j : {-1.f,0.f,1.f}) { dot(50+8*j,cy-4,2,trim); dot(48+8*j,cy+4,2,trim); }
        } else if (has("zip") || k==4 || k==5) {
            line(50,cy-9,50,cy+9,2,trim);
            box(46,cy-6,4,6,1,trim);
        } else if (k==0 || has("logo") || has("jersey") || has("graphic")) {
            // Small initial from the actual design title. No imitation logos.
            const auto at = r.text.find_first_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789");
            if (at != std::string::npos && sz >= 100*s) {
                dot(50,cy,10,trim);
                d.text(SF_GLYPH,r.text.substr(at,1),x+38*u,y+cy*u-10*s,24*u,20*s,
                       su_lum(trim) > .48f ? SU_INK : SU_WHITE,1,false);
            }
        }
    };
    if (k==6 || (k==13 && !has("legging"))) {
        if (k==6) {
            for (float j : {-1.f,1.f}) {
                line(50+16*j,46,50+19*j,25,3,a);
                dot(50+12*j,48,12,a);
                line(50+20*j,44,50+14*j,39,2,trim);
            }
            box(25,55,50,6,3,a);
        } else {
            box(24,32,52,9,4,a);
            for (float j : {-1.f,1.f}) line(50+17*j,39,50,59,14,a);
            line(28,36,72,36,2,trim);
        }
    } else if ((k>=10 && k<=14) || k==8) {
        const bool dress = k==8;
        const bool skirt = (dress && !has("jumpsuit")) || k==12;
        const float top = dress ? 44.f : 26.f;
        const float bottom = k==11 || (k==12 && has("mini")) ? 55.f : 71.f;
        if (dress) {
            box(36,24,28,24,4,a);
            dot(50,23,7,paper);
            line(37,44,63,44,3,trim);
        }
        const float wide = has("baggy") || has("wide") || has("cargo") ? 19.f : 14.f;
        if (skirt) {
            box(35,top,30,bottom-top,3,a);
            for (float j : {-1.f,1.f}) line(50+9*j,top+2,50+18*j,bottom-2,12,a);
            print(top+(bottom-top)*.5f);
        } else {
            for (float j : {-1.f,1.f}) {
                line(50+7*j,top,50+12*j,bottom,wide,a);
                if (has("cargo")) box(45+13*j,top+10,10,8,2,trim);
                if (has("rip")) line(46+11*j,53,54+11*j,52,2,trim);
            }
        }
        box(34,top,32,5,2,a);
        line(36,top+2,64,top+2,2,trim);
    } else if ((k>=0 && k<=9) || k==28 || k==29) {
        const bool crop = has("crop") || has("bra top") || has("bustier");
        const bool tank = has("tank") || has("halter") || has("sleeveless") || k==5 || k==7 || k==28;
        const bool longCut = has("long sleeve") || (k>=2 && k<=4);
        const float bottom = crop ? 53.f : k==9 ? 48.f : 69.f;
        if (k==3) { dot(50,30,15,a); dot(50,30,10,seam); }
        for (float j : {-1.f,1.f}) {
            if (!tank) line(50+14*j,30,50+25*j,longCut ? 63.f : 43.f,13,a);
            if (k==9) line(50+7*j,45,50+12*j,71,14,a);
        }
        box(33,24,34,bottom-24,5,a);
        dot(50,24,tank ? 11.f : 7.f,k==3 ? seam : paper);
        line(35,bottom-3,65,bottom-3,2,trim);
        if (k==1 && !has("jersey")) {
            for (float j : {-1.f,1.f}) line(50,33,50+9*j,26,3,trim);
            for (float i=0; i<4; ++i) dot(50,39+6*i,1.3f,trim);
        } else if (k==3) {
            for (float j : {-1.f,1.f}) line(50+5*j,33,50+6*j,44,1.5f,trim);
            box(39,52,22,10,3,trim);
        } else print((bottom+29)/2);
    } else if (k==15 || k==16) {
        const bool heel = has("heel") || has("stiletto");
        const float top = has("boot") || k==16 ? 20.f : has("high") ? 31.f : 42.f;
        if (heel) {
            line(32,38,32,65,4,a); line(32,38,55,60,11,a);
            box(51,55,24,10,4,a); line(53,62,74,62,2,trim);
        } else {
            box(27,top,23,64-top,5,a);
            line(43,47,66,59,16,a);
            box(27,52,49,15,6,a);
            box(27,63,49,5,2,trim);
            line(30,top+4,47,top+4,3,trim);
            if (k==15) for (float i=0; i<3; ++i) line(45+5*i,53+2*i,50+5*i,46+2*i,2,trim);
        }
    } else if (k==17 || k==18 || k==19) {
        dot(49,43,22,a);
        if (k==17) {
            box(24,45,has("cap") ? 56.f : 50.f,8,4,trim);
            box(27,53,44,12,0,paper);
            if (has("beanie")) dot(49,22,6,a);
            else line(49,23,49,44,1.5f,trim);
        } else {
            box(27,42,44,23,7,a);
            box(32,36,36,10,5,trim);
            if (k==19) box(43,54,14,5,2,trim);
            else line(46,38,40,44,2,SU_WHITE);
        }
    } else if (k==20 || k==21) {
        const bool buds = k==21 && has("earbud");
        if (k==21 && !buds) { ring(50,43,22,6,a); box(32,48,36,21,0,paper); }
        if (k==20) line(22,40,78,40,4,a);
        for (float j : {-1.f,1.f}) {
            const float cx=50+(k==21 ? 21 : 14)*j;
            if (k==20) {
                box(cx-12,37,24,19,has("round") ? 9.f : 5.f,a);
                line(cx-4,47,cx+1,41,2,trim);
            } else {
                box(cx-6,41,12,19,5,a);
                if (buds) line(cx,47,cx,65,5,a);
                line(cx,45,cx,53,2,trim);
            }
        }
    } else if (k==22 || k==23 || k==24 || k==25 || k==39) {
        if (k==23) {
            box(42,18,16,54,4,a); dot(50,45,17,a); dot(50,45,13,trim);
            line(50,45,50,36,2,a); line(50,45,57,48,2,a);
        } else if (k==39) {
            for (float j : {-1.f,1.f}) {
                const float cx=50+14*j;
                dot(cx,34,4,a);
                if (has("hoop")) ring(cx,46,10,3,a);
                else if (!has("stud")) { line(cx,37,cx,51,2,a); dot(cx,53,6,a); }
            }
        } else {
            ring(50,44,20,k==22 ? 3.f : 6.f,a);
            if (k==25) { dot(50,25,8,a); gleam(50,25,4); }
            if (k==22 && !has("choker")) dot(50,64,6,a);
            if (has("bead")) for (float j : {-1.f,1.f}) {
                dot(50+20*j,44,5,a); dot(50+14*j,58,5,a);
            }
        }
    } else if (k==26 || k==27) {
        if (k==27) {
            ring(50,37,13,5,a); box(28,36,44,30,6,a);
            line(33,47,67,47,2,trim); box(47,43,6,8,2,trim);
        } else {
            box(35,36,30,29,8,a); line(41,55,27,41,8,a);
            for (float i=0; i<4; ++i) box(35+8*i,i==1 ? 22.f : 27.f,6,20,3,a);
            line(37,61,63,61,3,trim);
        }
    } else if (k==31) {
        const bool buzz = has("buzz") || has("fade") || has("crew cut");
        const bool curls = has("curly") || has("curls") || has("afro") || has("waves") || has("wavy");
        const bool pony = has("pony") || has("tail");
        const bool bun = has("bun") || has("knot");
        const bool braid = has("braid") || has("cornrow") || has("locs");
        const float end = has("bob") ? 58.f : has("long") || has("mullet") || braid ? 71.f : 50.f;
        if (has("twin bun")) { dot(33,26,10,a); dot(67,26,10,a); }
        else if (bun) dot(58,23,12,a);
        if (pony) { dot(65,31,11,a); line(67,29,75,59,11,a); }
        dot(50,42,22,a);
        if (!buzz && !bun && !pony) for (float j : {-1.f,1.f}) {
            line(50+16*j,38,50+18*j,end,10,a);
            if (curls) for (float i=0; i<3; ++i) dot(50+18*j,35+9*i,10,a);
            if (braid) for (float i=0; i<5; ++i) line(50+15*j,41+6*i,50+21*j,45+6*i,2,trim);
        }
        box(36,buzz ? 30.f : 36.f,28,buzz ? 36.f : 30.f,14,paper);
        if (!buzz) {
            line(36,40,has("part") ? 47.f : 59.f,29,9,a);
            line(38,34,47,28,2,trim);
        }
        if (has("bang") || has("fringe")) box(35,31,30,11,3,a);
        if (has("hawk") || has("spik")) box(45,14,10,15,3,a);
    } else if (k==32 || k==34) {
        for (int j=0; j<4; ++j) {
            const float cx = 30.f+10*j;
            line(cx+5,23,cx-2,47,8,a);
            line(cx-2,46,cx+5,69,8,has("ombre") ? b : j%2 ? b : a);
            line(cx+3,26,cx,36,1.5f,seam);
        }
    } else if (k==41) {
        for (float j : {-1.f,1.f}) {
            line(50,39,50+18*j,29,3,a);
            if (!has("shaved")) for (float i=0; i<3; ++i) line(50,46+6*i,50+(15-4*i)*j,39+7*i,2,trim);
        }
    } else if (k==33) {
        for (float j : {-1.f,1.f}) {
            line(50,40,50+14*j,45,6,a);
            if (!has("mustache") || has("chin")) {
                line(50+18*j,36,50+13*j,55,7,a);
                line(50+13*j,54,50,61,has("stubble") ? 4.f : 10.f,a);
            }
        }
    } else if (k==35 || k==36) {
        if (has("lip") || (has("glossy") && k==36)) {
            dot(41,42,10,a); dot(59,42,10,a);
            box(28,42,44,14,7,a); line(31,45,69,45,2,trim);
            line(44,51,54,51,2,SU_WHITE);
        } else {
            for (float j : {-1.f,1.f}) {
                line(50+23*j,35,50+10*j,31,5,a);
                line(50+10*j,31,50,37,5,a);
                line(50+22*j,48,50,56,2,SU_WHITE);
                line(50+22*j,48,50,39,k==36 ? 6.f : 2.f,k==36 ? a : SU_WHITE);
            }
            dot(50,48,8,a); dot(50,48,4,trim); dot(52,46,2,SU_WHITE);
            if (has("cat eye") || has("liner")) line(67,47,78,39,3,a);
            if (has("shimmer") || has("glam")) gleam(67,58,4);
        }
    } else if (k==37) {
        for (float j : {-1.f,0.f,1.f}) {
            const float cx=50+17*j, top=j==0 ? 24.f : 31.f;
            box(cx-7,top,14,34,7,a);
            if (has("french") || has("tips")) box(cx-6,top+2,12,6,3,trim);
            line(cx-4,top+10,cx-4,top+21,1.5f,su_a(SU_WHITE,.72f));
            if (has("star") || has("glitter") || has("celestial")) gleam(cx,top+16,3);
            if (has("heart")) { dot(cx-2,top+14,2.5f,trim); dot(cx+2,top+14,2.5f,trim); dot(cx,top+17,2,trim); }
        }
    } else if (k==40) {
        for (float j=0; j<6; ++j) box(24+9*j,39,7,14,3,a);
        gleam(64,37,5);
    } else {
        // No known silhouette: identify the design by its actual title.
        ring(50,45,20,2,a);
        const auto at = r.text.find_first_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789");
        if (at != std::string::npos)
            d.text(SF_PROMPT,r.text.substr(at,1),
                   x+31*u,y+45*u-14*s,38*u,28*s,a,1,false);
        if (k==38 && has("shaded")) for (float i=-1; i<=1; ++i) line(43+6*i,62,46+6*i,58,1,a);
    }
    if (sz>=86*s)
        d.text(SF_GLYPH,"SKETCH",x,y+90*u-10*s,sz,20*s,su_a(SU_WHITE,.82f),1,false);
}
'@

    $eol = [string][char]10
    if ($shop.Contains(([string][char]13 + [char]10))) { $eol = [string][char]13 + [char]10 }
    $art = $art -replace '\r?\n', $eol
    $replaceAt = $shop.LastIndexOf('        SuCol a{}, b{};', $start, [StringComparison]::Ordinal)
    if ($replaceAt -le $image -or ($start - $replaceAt) -gt 80) { throw 'Unexpected illustration locals.' }
    $shop = $shop.Remove($replaceAt, $end - $replaceAt).Insert($replaceAt, '        vv_style_sketch(d, r, x, y, sz, s);')
    $shop = $shop.Insert($fn, $art + $eol + $eol)
    $shop = $shop.Replace($palette, $dyes)
    # su_pad() detects the leading Pad: marker. Preserve custom editor keys
    # and the host's controller-specific hints, including the colour wheel.
    $picture = $picture.Replace($tip, '// Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).' + $eol +
        '        v.keys += "   Sketches show the style. Try on for the exact look.";')
    if ($CheckOnly) {
        return [pscustomobject]@{ Shop = $shop; Pictures = $picture }
    }
    $utf8 = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText($panel, $shop, $utf8)
    [IO.File]::WriteAllText($thumbs, $picture, $utf8)
}
