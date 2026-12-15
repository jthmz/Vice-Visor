// SPDX-License-Identifier: GPL-3.0-or-later
// Vice Visor Studio. The runner can request one visit to the Clothes page.
// Consume on Modmee's normal input thread, without forwarding keys, changing
// the story character, or accepting paths, item IDs or other data.
namespace vv_clothes {
HANDLE request = nullptr;
HANDLE random_request = nullptr;
HANDLE fitting = nullptr;
HANDLE fitting_end = nullptr;
bool capturing = false;
ULONGLONG return_until = 0;
ULONGLONG retry_until = 0;
bool retry_random = false;
bool initialized = false;

void init()
{
    if (!initialized) {
        initialized = true;
        const auto name = L"Local\\ViceVisor.Clothes.v1." + std::to_wstring(GetCurrentProcessId());
        request = CreateEventW(nullptr, FALSE, FALSE, name.c_str());
        const auto roll = L"Local\\ViceVisor.RandomOutfit.v1." + std::to_wstring(GetCurrentProcessId());
        random_request = CreateEventW(nullptr, FALSE, FALSE, roll.c_str());
        // The runner only waits on these two auto-reset events. The editor
        // still reads its controller normally, even while gameplay is muted.
        const auto pid = std::to_wstring(GetCurrentProcessId());
        fitting = CreateEventW(nullptr, FALSE, FALSE, (L"Local\\ViceVisor.Fitting.v1." + pid).c_str());
        fitting_end = CreateEventW(nullptr, FALSE, FALSE, (L"Local\\ViceVisor.FittingEnd.v1." + pid).c_str());
        if (!fitting || !fitting_end)
            logf("vice clothes: fitting events unavailable, using the editor's own controls");
        if (!random_request)
            logf("vice clothes: random shortcut unavailable, use Clothes > Surprise me");
        if (!request)
            logf("vice clothes: shortcut unavailable, use the editor key");
    }
}

void capture(bool active)
{
    init();
    if (!fitting || !fitting_end) return;
    if (active) {
        if (!capturing) logf("vice clothes: requesting gameplay input pause");
        capturing = true;
        SetEvent(fitting);
    } else if (capturing) {
        // Discard an unread pulse before handing input back to the player.
        ResetEvent(fitting);
        SetEvent(fitting_end);
        capturing = false;
        logf("vice clothes: returning gameplay input");
    }
}

// The editor unlocks its own pad before the story player reappears. Keep
// gameplay quiet through that short handoff, but never trust a stuck hide.
void tick(bool open, bool returning, ULONGLONG now)
{
    if (open)
        return_until = 0;
    else if (capturing && !return_until)
        return_until = now + 4500; // the stock closing outfit can take 4 s
    capture(open || (capturing && returning && now < return_until));
}

bool take(bool& random)
{
    init();
    // Drain both every tick, including while busy. Normal Clothes wins a tie.
    const bool ordinary = request && WaitForSingleObject(request, 0) == WAIT_OBJECT_0;
    const bool roll = random_request && WaitForSingleObject(random_request, 0) == WAIT_OBJECT_0;
    random = roll && !ordinary;
    return ordinary || roll;
}

// A quick second visit may arrive while Modmee is returning the controller.
// Match the runner's 250 ms handoff. Never reopen on focus return, while the
// editor is already open, or after a long scene transition.
bool take_for_editor(bool& random, bool eligible, bool releasing, ULONGLONG now)
{
    bool roll = false;
    const bool fresh = take(roll);
    random = false;
    if (!eligible || now >= retry_until) retry_until = 0;
    if (!eligible) return false;
    if (fresh) {
        retry_random = roll;
        retry_until = now + 250;
    }
    if (releasing || !retry_until) return false;
    retry_until = 0;
    random = retry_random;
    return true;
}

void stop()
{
    if (capturing)
        capture(false);
    if (fitting)
        CloseHandle(fitting);
    if (fitting_end)
        CloseHandle(fitting_end);
    fitting = fitting_end = nullptr;
    return_until = 0;
    retry_until = 0;
    retry_random = false;
    if (request)
        CloseHandle(request);
    if (random_request)
        CloseHandle(random_request);
    random_request = nullptr;
    request = nullptr;
    initialized = false;
}

void select_page()
{
    for (int i = 0; i < WD_NPAGES; ++i) {
        if (std::string_view(WD_PAGES[i].tab) != "Clothes")
            continue;
        g_cc.page = P_WD - i;
        g_cc.search.clear();
        g_cc.sel = g_cc.top = 0;
        g_su_reselect = true; // rest on the worn piece, never on a new try-on
        g_cpad.mute |= g_cpad.was;
        g_cpad.a_at = -1;
        if (g_cpad.was & cpad::A)
            g_cpad.used = g_now;
        logf("vice clothes: opened Clothes from Vice Life");
        return;
    }
}
} // namespace vv_clothes
