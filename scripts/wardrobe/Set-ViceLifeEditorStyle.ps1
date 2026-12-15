#requires -Version 5.1
# SPDX-License-Identifier: GPL-3.0-or-later
# Applied only to the staged Modmee 0.31.21 source by Build-ViceLifeWardrobe.
function Set-ViceLifeEditorStyle {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$SourceRoot)

    $panel = Join-Path $SourceRoot 'shopui.inc'
    $wear = Join-Path $SourceRoot 'wear_ui.inc'
    if ((Get-FileHash -LiteralPath $panel -Algorithm SHA256).Hash -ne '703C9BB49DB86C278FDE016DF32EB50D6A0DC40AB39F35678BEE7CDDDEE3B406') {
        throw 'Unexpected Modmee shop UI. Review its layout before applying the Vice Life style.'
    }
    # Keep both files in memory until all anchors match. No changes to input,
    # hit boxes, row order, the preview itself or save data.
    $stage = @{ Text = [IO.File]::ReadAllText($panel) }
    function Set-EditorFragment([string]$Old, [string]$New) {
        $first = $stage.Text.IndexOf($Old, [StringComparison]::Ordinal)
        if ($first -lt 0 -or $first -ne $stage.Text.LastIndexOf($Old, [StringComparison]::Ordinal)) {
            throw "Expected one Vice Life style anchor for $Old."
        }
        $stage.Text = $stage.Text.Replace($Old, $New)
    }

    # Tinted navy surface and one mint focus colour across page, rack and card.
    Set-EditorFragment '0.035f, 0.04f, 0.055f, 1.f' '0.036f, 0.045f, 0.098f, 1.f'
    Set-EditorFragment '0.78f, D2D1::ColorF(0.05f, 0.055f, 0.075f, 1.f' '0.78f, D2D1::ColorF(0.066f, 0.079f, 0.148f, 1.f'
    Set-EditorFragment '0.06f, 0.065f, 0.085f, 1.f' '0.082f, 0.089f, 0.167f, 1.f'
    Set-EditorFragment '0.022f, 0.025f, 0.034f, 1' '0.028f, 0.034f, 0.076f, 1'
    Set-EditorFragment 'DWRITE_FONT_STRETCH_CONDENSED, 12.5f' 'DWRITE_FONT_STRETCH_CONDENSED, 15.f'
    # The original "fit" match gave Outfits the running figure from Fit & Motion.
    Set-EditorFragment '    if (has("fit") || has("motion"))' @'
    if (has("outfit"))
        return L"\U0001F6CD";
    if (has("settings"))
        return L"\u2699";
    if (has("fit") || has("motion"))
'@
    Set-EditorFragment 'const float kx = RW / 2 - (pad ? 15 : 25) * s;' 'const float kx = RW / 2 - (pad ? 20 : 25) * s;'
    Set-EditorFragment 'ch - 6 * s, 12 * s, SU_WHITE);' 'ch - 6 * s, 12 * s, SU_TEAL);'
    Set-EditorFragment '        d.wtext(SF_RAIL, su_tab_glyph(v.tabs[t]), 0, y + 5 * s, RW, ch * 0.58f, on ? SU_INK : su_a(SU_WHITE, hov ? 1.f : 0.82f), 1);' @'
        const auto label = su_tab_name(v.tabs[t], true);
        const bool wardrobe = label == "CLOTHES" || label == "OUTFITS";
        const bool compact = ch < 54 * s;
        const auto ink = on ? SU_INK : hov ? SU_WHITE : wardrobe ? SU_TEAL : su_a(SU_WHITE, 0.78f);
        if (!compact)
            d.wtext(SF_RAIL, su_tab_glyph(v.tabs[t]), 0, y + 3 * s, RW, ch * 0.56f, ink, 1);
'@
    Set-EditorFragment '        d.text(SF_RAILT, su_tab_name(v.tabs[t], true), 4 * s, y + ch * 0.60f, RW - 8 * s, ch * 0.30f, on ? SU_INK : su_a(SU_WHITE, hov ? 0.9f : 0.55f), 1);' @'
        d.text(SF_RAILT, label, 6 * s, compact ? y : y + ch * 0.55f, RW - 12 * s, compact ? ch : ch * 0.39f, ink, 1);
'@
    Set-EditorFragment 'd.diamond(RW - 22 * s, y + 15 * s, 4 * s, on ? SU_GOLD_INK : SU_GOLD);' 'd.diamond(RW - (compact ? 6 : 22) * s, y + (compact ? ch / 2 : 15 * s), 3.5f * s, on ? SU_INK : SU_GOLD);'
    Set-EditorFragment 'const SuCol kc = on ? SU_WHITE : hov ? su_a(SU_WHITE, 0.85f) : SU_DIM;' 'const SuCol kc = on ? SU_TEAL : hov ? SU_WHITE : su_a(SU_WHITE, 0.74f);'
    Set-EditorFragment 'tw - 16 * s - (ch ? 10 * s : 0), 3 * s, SU_WHITE);' 'tw - 16 * s - (ch ? 10 * s : 0), 3 * s, SU_TEAL);'
    Set-EditorFragment 'cw, ch, rr, sel ? su_a(SU_WHITE, 0.13f)' 'cw, ch, rr, sel ? su_a(SU_TEAL, 0.12f)'
    Set-EditorFragment 'cw, ch, rr, SU_WHITE, 2.5f * s);' 'cw, ch, rr, SU_TEAL, 3.f * s);'
    Set-EditorFragment 'bh, t ? SU_WHITE : SU_INK, 1);' 'bh, SU_INK, 1);'

    # Let the current page be the headline. Keep the character and attribution
    # visible, including when a player goes directly to the Clothes page.
    Set-EditorFragment '    // the head: "MODMEE", whose look it is (big), what is on them' @'
    // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
    const int vv_tabs = static_cast<int>(v.tabs.size());
    const bool vv_has_tab = v.tab >= 0 && v.tab < vv_tabs;
    auto vv_page = vv_has_tab ? su_tab_name(v.tabs[v.tab], true) : std::string("CHARACTER");
    if (vv_page == "MAKEUP" && v.kind >= 0 && v.kind < static_cast<int>(v.kinds.size()) && v.kinds[v.kind] == "Nails")
        vv_page = "NAILS";
    const bool vv_player = !v.npc_session && (v.who == 1 || v.who == 2);
    const bool vv_naming = v.sel >= 0 && v.sel < static_cast<int>(v.rows.size()) && v.rows[v.sel].naming;
'@
    Set-EditorFragment '        d.text(SF_EYEBROW, "MODMEE  \xC2\xB7  CHARACTER", tx, cy0 + 12 * s, tw, 18 * s, SU_PINK);' @'
        const std::string eyebrow = "VICE LIFE  /  MODMEE    \xC2\xB7    " + su_upper(title);
        d.text(SF_EYEBROW, eyebrow, tx, cy0 + 10 * s, tw, 18 * s, SU_TEAL);
'@
    Set-EditorFragment 'd.text(SF_TITLE, su_upper(title.empty() ? "Character" : title),' 'd.text(SF_TITLE, vv_page,'
    Set-EditorFragment '        d.text(SF_SUB, sub, tx, cy0 + 68 * s, tw, 22 * s, SU_DIM);' @'
        if (vv_player && vv_naming)
            sub = "Name this look or keep its number";
        else if (vv_player && vv_page == "OUTFITS")
            sub = "Keep clothes and accessories together";
        else if (vv_player && vv_page == "SAVED")
            sub = "Save a full look or wear one again";
        else if (vv_player && (vv_page == "FACE" || vv_page == "BODY"))
            sub = su_pad(v) ? "D-pad to adjust    R3 to change view" : "Left/right to adjust    Drag to turn";
        else if (vv_player && v.kinds.size() > 1)
            sub = "Up/down to browse    Left/right for category";
        d.text(SF_SUB, sub, tx, cy0 + 68 * s, tw, 22 * s, su_a(SU_WHITE, 0.8f));
'@

    # The shortcut navigates to the matching save row. Show what the next
    # press will do, including while a try-on or the name field has focus.
    Set-EditorFragment '    // the panel''s foot: a line, the note (what just happened), a turning ring while something is busy' @'
    if (vv_has_tab && vv_player && v.can_save && !v.cmp && !v.load) {
        const bool pad = su_pad(v);
        const bool outfit = vv_page == "CLOTHES" || vv_page == "ACCESSORIES" || vv_page == "OUTFITS";
        std::string hint;
        if (vv_naming)
            hint = pad ? "B / Circle    Skip naming" : "Esc    Skip naming";
        else if (v.vv_preview)
            hint = pad ? "A / Cross    Keep preview" : "Enter    Keep preview";
        else if (v.enter == "Save") {
            hint = pad ? "A / Cross" : "Enter";
            hint += outfit ? "    Save outfit" : "    Save character";
        } else if (!pad || v.vv_pad_save) {
            hint = pad ? "X / Square" : "Ctrl+S";
            hint += outfit ? "    Go to Save outfit" : "    Go to Save look";
        }
        if (!hint.empty())
            d.text(SF_SUB, hint, LX0 + 138 * s, static_cast<float>(L.cnt_y), LW - 142 * s, 30 * s, SU_TEAL, 2);
    }
'@

    # Keep all actions. Don't repeat keyboard equivalents beside controller
    # buttons. A search reminder has no click action or gamepad equivalent.
    Set-EditorFragment '    if (search)' '    if (search && !su_pad(v))'
    Set-EditorFragment '"DPAD_LR", "Kind", 24' '"DPAD_LR", "Category", 24'
    Set-EditorFragment '"LBRB", "Category"' '"LBRB", "Page"'
    Set-EditorFragment '"A", "Keep", 4, v.sel' '"A", "Wear", 4, v.sel'
    Set-EditorFragment '            both = tot <= W - PW - 80 * s;' '            both = !padf && tot <= W - PW - 80 * s;'
    Set-EditorFragment '"WEAR", "Enter", wear_row >= 0' '"WEAR", su_pad(v) ? "" : "Enter", wear_row >= 0'
    Set-EditorFragment '"REDO", "Ctrl+Y", v.can_redo' '"REDO", su_pad(v) ? "" : "Ctrl+Y", v.can_redo'
    Set-EditorFragment '"UNDO", "Ctrl+Z", v.can_undo' '"UNDO", su_pad(v) ? "" : "Ctrl+Z", v.can_undo'
    # Keep the angle shortcut beside the camera views without moving their hit boxes.
    Set-EditorFragment '        vx -= tot;' @'
        if (v.vv_angle && !v.load && !vv_naming) {
            const char* angle = su_pad(v) ? "L3    NEXT ANGLE" : "CTRL+R    NEXT ANGLE";
            const float aw = su_width(SF_SUBTAB, angle) + 24 * s;
            d.round(vx - aw, vy - 46 * s, aw, vh, 6 * s, su_a(SU_INK, 0.8f));
            d.text(SF_SUBTAB, angle, vx - aw, vy - 46 * s, aw, vh, SU_TEAL, 1);
        }
        vx -= tot;
'@
    $panelText = $stage.Text

    # The panel's active input follows exactly the condition from cc_build.
    # Keep the original NPC warning and conditional watch/hair instructions.
    $stage.Text = [IO.File]::ReadAllText($wear)
    Set-EditorFragment '        const std::string pick = std::string(kinds.size() > 1 ? "Pick a kind above (Left/Right). " : "") +' @'
        // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
        const bool pad = g_cfg.pad && g_cpad.used > g_cpad.kb && g_now - g_cpad.used < 600;
        const std::string pick = pad ?
            std::string(kinds.size() > 1 ? "D-pad left/right changes category. " : "") +
                (sel == 23 ? "A keeps a watch or removes it." :
                 stack ? "Press A to add or remove a piece." : "Highlight a piece to preview it. Press A to wear it.") :
            std::string(kinds.size() > 1 ? "Left/right changes category. " : "") +
'@
    Set-EditorFragment 'cc_row(v, 4, "Enter keeps a cut. Follow game hairstyle' 'cc_row(v, 4, std::string(pad ? "A" : "Enter") + " keeps a cut. Follow game hairstyle'
    Set-EditorFragment 'pick + " It stays in every look and through the story; what you choose in a shop or at a barber''s is kept too."' 'pick + " Changes carry into the story."'
    $encoding = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText($panel, $panelText, $encoding)
    [IO.File]::WriteAllText($wear, $stage.Text, $encoding)
}
