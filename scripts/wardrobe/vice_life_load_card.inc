// SPDX-License-Identifier: GPL-3.0-or-later
// Vice Visor Studio. Draw only while Modmee's own loading layer is visible.
// Each segment is a real milestone. No guessed percentages or fake timer.
{
    const int step = std::clamp(g_sua.load, 1, 4);
    const bool ready = step == 4;
    const bool slow = !ready && g_sua.load_ms >= 5000;
    const auto accent = ready ? SU_GOLD : SU_TEAL;
    const float mx = (PW + W) * .5f;
    const float width = std::min(528.f * s, std::max(0.f, W - PW - 32.f * s));
    const float x = mx - width * .5f, y = H * .48f - 188.f * s;
    const int portrait = g_sua.load_slot == 1 ? 0 : g_sua.load_slot == 2 ? 1 : 4;
    d.round(x, y, width, 376 * s, 22 * s, su_a(SU_WHITE, .045f));
    d.frame(x, y, width, 376 * s, 22 * s, su_a(accent, .21f), s);
    const float cy = y + 82 * s;
    su_avatar(d, portrait, g_sua.load_who, mx, cy, 43 * s, s, true, g_sua.load_key);
    d.ring(mx, cy, 52 * s, su_a(accent, .22f), 2 * s);
    if (ready)
        d.ring(mx, cy, 52 * s, accent, 2.5f * s);
    else
        su_spin(d, mx, cy, 52 * s, su_spin_phase(), s * 1.35f);

    auto line = [&](SuFont font, const std::string& text, float top, float h, SuCol color) {
        d.text(font, text, x + 16 * s, y + top * s, std::max(0.f, width - 32 * s), h * s, color, 1);
    };
    line(SF_EYEBROW, "VICE LIFE   /   STUDIO", 149, 24, accent);
    line(SF_TITLE, g_sua.load_who.empty() ? "Character" : g_sua.load_who, 174, 48, SU_WHITE);
    constexpr const char* stages[]{"Preparing your preview", "Fitting clothes", "Finishing your look", "Ready"};
    std::string label = stages[step - 1];
    if (slow)
        label += "  /  " + std::to_string(g_sua.load_ms / 1000) + "s";
    line(SF_ROW_B, label, 230, 34, SU_WHITE);
    const float gap = 7 * s, total = width * .72f, segment = (total - 2 * gap) / 3;
    for (int i = 0; i < 3 && segment > 0; ++i) {
        const auto ink = i < step - 1 ? SU_TEAL : i == step - 1 ? SU_PINK : su_a(SU_WHITE, .14f);
        d.round(mx - total * .5f + i * (segment + gap), y + 280 * s, segment, 5 * s, 2.5f * s, ink);
    }
    if (ready)
        line(SF_SUB, g_sua.load_how, 310, 32, SU_DIM);
    else if (slow)
        line(SF_SUB, su_pad(v) ? "Still loading. Press B to close and retry." :
                                  "Still loading. Press Esc to close and retry.", 310, 32, SU_WHITE);
    else
        line(SF_SUB, su_pad(v) ? "B   Close editor" : "Esc   Close editor", 310, 32, SU_DIM);
}
