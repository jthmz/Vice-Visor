// SPDX-License-Identifier: GPL-3.0-or-later
// Vice Life. The runner can request one visit to a known editor page.
// Consume on Modmee's normal input thread, without forwarding keys, changing
// the story character, or accepting paths, item IDs or other data.
namespace vv_clothes {
enum class Page { none, clothes, face, body, hair, makeup, nails, accessories, outfits, saved, random };
struct Route { Page page; const wchar_t* name; };
// Normal Clothes wins ties. A random try-on never overrides navigation.
// Keep complete prefixes in the binary. New-ViceLifeStudio checks for
// the original Clothes prefix before installing a story wardrobe core.
constexpr Route routes[] = {
    {Page::clothes, L"Local\\ViceVisor.Clothes.v1."},
    {Page::face, L"Local\\ViceVisor.Face.v1."},
    {Page::body, L"Local\\ViceVisor.Body.v1."},
    {Page::hair, L"Local\\ViceVisor.Hair.v1."},
    {Page::makeup, L"Local\\ViceVisor.Makeup.v1."},
    {Page::nails, L"Local\\ViceVisor.Nails.v1."},
    {Page::accessories, L"Local\\ViceVisor.Accessories.v1."},
    {Page::outfits, L"Local\\ViceVisor.Outfits.v1."},
    {Page::saved, L"Local\\ViceVisor.Saved.v1."},
    {Page::random, L"Local\\ViceVisor.RandomOutfit.v1."}
};
constexpr DWORD capacity = sizeof(routes) / sizeof(routes[0]);
static_assert(capacity <= MAXIMUM_WAIT_OBJECTS);
HANDLE requests[capacity]{};
Page pages[capacity]{};
DWORD count = 0;
HANDLE fitting = nullptr;
HANDLE fitting_end = nullptr;
bool capturing = false;
constexpr ULONGLONG handoff_ms = 250;
ULONGLONG opening_until = 0;
ULONGLONG return_until = 0;
ULONGLONG retry_until = 0;
Page retry_page = Page::none;
bool initialized = false;

void init()
{
    if (!initialized) {
        initialized = true;
        const auto pid = std::to_wstring(GetCurrentProcessId());
        for (const auto& route : routes) {
            const auto name = route.name + pid;
            if (HANDLE h = CreateEventW(nullptr, FALSE, FALSE, name.c_str())) {
                requests[count] = h;
                pages[count++] = route.page;
            } else {
                logf("vice clothes: shortcut unavailable: %ls", route.name);
            }
        }
        // The runner only waits on these two auto-reset events. The editor
        // still reads its controller normally, even while gameplay is muted.
        fitting = CreateEventW(nullptr, FALSE, FALSE, (L"Local\\ViceVisor.Fitting.v1." + pid).c_str());
        fitting_end = CreateEventW(nullptr, FALSE, FALSE, (L"Local\\ViceVisor.FittingEnd.v1." + pid).c_str());
        if (!fitting || !fitting_end)
            logf("vice clothes: fitting events unavailable, using the editor's own controls");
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
    if (!open) opening_until = 0;
    if (open)
        return_until = 0;
    else if (capturing && !return_until)
        return_until = now + 4500; // the stock closing outfit can take 4 s
    capture(open || (capturing && returning && now < return_until));
}

Page take()
{
    init();
    if (!count) return Page::none;
    // One nonblocking wait on an idle frame. Drain simultaneous requests
    // even if this visit is ineligible, so they cannot reopen the editor.
    const DWORD i = WaitForMultipleObjects(count, requests, FALSE, 0) - WAIT_OBJECT_0;
    if (i >= count) return Page::none;
    for (DWORD j = i + 1; j < count; ++j)
        WaitForSingleObject(requests[j], 0);
    return pages[i];
}

// A quick second visit may arrive while Modmee is returning the controller.
// Match the runner's 250 ms handoff. Never reopen on focus return, while the
// editor is already open, or after a long scene transition.
Page take_for_editor(bool eligible, bool releasing, ULONGLONG now)
{
    const Page fresh = take();
    if (!eligible || now >= retry_until) retry_until = 0;
    if (!eligible) return Page::none;
    if (fresh != Page::none) {
        retry_page = fresh;
        retry_until = now + handoff_ms;
    }
    if (releasing || !retry_until) return Page::none;
    retry_until = 0;
    return retry_page;
}

// A separate controller reader can see the opener a frame after F10.
// Ignore just that confirmation during handoff. Both latches remain set
// until release, even if the user holds the button past the deadline.
void settle_confirm(CcPadHit& hit, CcKey& enter, ULONGLONG now)
{
    if (now >= opening_until) return;
    enter.was = true;
    hit.a = hit.a_down = false;
    g_cpad.a_at = -1;
    g_cpad.mute |= g_cpad.was & cpad::A;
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
    opening_until = 0;
    return_until = 0;
    retry_until = 0;
    retry_page = Page::none;
    while (count) {
        --count;
        CloseHandle(requests[count]);
        requests[count] = nullptr;
    }
    initialized = false;
}

Page save_page(int page)
{
    if (page == P_OUTFITS) return Page::outfits;
    for (int i = 0; i < WD_NPAGES; ++i)
        if (page == P_WD - i) {
            const std::string_view tab = WD_PAGES[i].tab;
            if (tab == "Clothes" || tab == "Jewellery and accessories") return Page::outfits;
        }
    return Page::saved;
}

// Navigate only. A new A / Enter press still goes through the host's own
// save or wear action. A held F10 confirmation must never do either.
void select_page(Page page)
{
    std::string_view tab;
    int kind = -1;
    switch (page) {
    case Page::face: g_cc.page = P_FACE; break;
    case Page::body: g_cc.page = P_BODY; break;
    case Page::saved: g_cc.page = P_SAVED; g_focus_slot = 0; break;
    case Page::outfits: g_cc.page = P_OUTFITS; break;
    case Page::hair: tab = "Hair and beard"; kind = 31; break;
    case Page::makeup: tab = "Makeup and nails"; kind = 36; break;
    case Page::nails: tab = "Makeup and nails"; kind = 37; break;
    case Page::accessories: tab = "Jewellery and accessories"; break;
    case Page::random:
    case Page::clothes: tab = "Clothes"; break;
    default: return;
    }
    if (!tab.empty()) {
        int i = 0;
        while (i < WD_NPAGES && tab != WD_PAGES[i].tab) ++i;
        if (i == WD_NPAGES) {
            logf("vice clothes: unavailable page: %s", tab.data());
            return;
        }
        g_cc.page = P_WD - i;
        if (kind >= 0) g_wd_sel[i] = kind;
    }
    g_cc.search.clear();
    g_cc.sel = g_cc.top = 0;
    g_su_reselect = !tab.empty(); // rest on the worn piece, never a new try-on
    g_cpad.mute |= g_cpad.was;
    g_cpad.a_at = -1;
    if (g_cpad.was & cpad::A) g_cpad.used = g_now;
    logf("vice clothes: opened editor page %d, category %d", g_cc.page, kind);
}
} // namespace vv_clothes
