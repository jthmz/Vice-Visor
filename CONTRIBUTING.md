# Contributing to Vice Visor

Thanks for helping. Vice Visor is a small project built on [VODKA](UPSTREAM.md), so a few habits keep it dependable.

## Before you start

- For a bug, open an issue with the template. Say what you did, what you expected and what happened, and attach the log.
- For a feature, open an issue first so we can agree on the shape before you write code.
- Vice Visor is for offline story mode only. Changes that touch online play, ship game files or bundle other projects' binaries will not be merged.

## Set up

You need Windows x64, rustup, Visual Studio C++ Build Tools, the Windows SDK and the DirectX Shader Compiler. The repository pins the Rust toolchain. See [Build this fork](README.md#build-this-fork).

## Make a change

1. Create a branch from `main`.
2. Keep the change small and about one thing.
3. Add or update a test for what you changed.
4. Run the checks:

   ```powershell
   .\scripts\check.ps1 -Scope Runtime
   .\scripts\check-ram-assist.ps1
   ```

   The plugin's tests in `plugins/vice-visor/tests` build with any C++17 compiler.
5. Open a pull request and fill in the template. Say what you could not test. The Windows checks must pass before a merge.

Never skip or disable a failing test to get a green check. If a test is wrong, fix the test and explain why.

## Changing the F10 menu's look

The menu is drawn in `crates/larp-gpu/src/overlay/visor`. Set `VICE_VISOR_PREVIEW` to a folder before running the tests to save pictures of the panels, and attach before and after pictures to your pull request. The Windows checks keep the same pictures as a download named `vice-visor-panels`.

## Style

- Match the code around you. Do not reformat files you are not changing: most of the tree is shared with upstream, and a formatting-only diff makes their fixes hard to merge.
- Write comments that say why, in plain words.
- Menu text is short, concrete and calm. No jargon the player has not seen on screen.

## Licence and credit

By contributing you agree that your work is released under the repository's [GPL licence](LICENSE). Keep existing credits and notices in place, and add one when you bring in someone else's work.

Please follow the [code of conduct](CODE_OF_CONDUCT.md).
