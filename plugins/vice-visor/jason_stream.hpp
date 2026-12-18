#pragma once

// Offline 1.0.2.1 only. The game ABI and entry check follow VISE 0.5.2
// scarlett_runtime.cpp (MIT, Copyright (c) 2026 letilav0). See third-party/vise.
// ViceHook exposes the mapped game base. No hooks or game code changes.
// The script task variant needs a type token owned by the calling script.
// Use the collection loader instead, with no completion callbacks.
using OutfitLoader = bool (*)(uint32_t, uint8_t, const void*, const void*);

inline OutfitLoader outfit_loader() noexcept {
    if (getGameVersion() != 1794606036u || getHookVersion() != 0x000900u) return nullptr;
    const auto base = static_cast<const uint8_t*>(getGameBase());
    if (!base) return nullptr;
    const auto address = base + 0x027993D0u;
    constexpr uint8_t expected[] = {
        0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec,
        0x98, 0x00, 0x00, 0x00, 0x89, 0xce, 0x48, 0x8d
    };
    MEMORY_BASIC_INFORMATION page{};
    if (!VirtualQuery(address, &page, sizeof(page)) || page.State != MEM_COMMIT ||
        (page.Protect & PAGE_GUARD) ||
        !(page.Protect & (PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)))
        return nullptr;
    __try {
        if (std::memcmp(address, expected, sizeof(expected))) return nullptr;
        return reinterpret_cast<OutfitLoader>(const_cast<uint8_t*>(address));
    } __except (EXCEPTION_EXECUTE_HANDLER) { return nullptr; }
}

inline bool stream_supported() noexcept { return outfit_loader() != nullptr; }

inline bool begin_stream(uint32_t collection) noexcept {
    const auto load = outfit_loader();
    if (!load || (collection & 0xffffu) == 0xffffu) return false;
    constexpr uint8_t script_owner = 6;
    alignas(32) uint64_t complete[4]{}, failed[4]{};
    __try {
        return load(collection, script_owner, complete, failed);
    } __except (EXCEPTION_EXECUTE_HANDLER) { return false; }
}
