# Security

## Reporting a problem

Please report security problems privately. Open the repository's **Security** tab and choose **Report a vulnerability**, or contact [@jthmz](https://github.com/jthmz) directly. Please do not open a public issue for something that could put players at risk.

Include the Vice Visor version, your Windows version, what you did and what happened. A log or a short script that reproduces the problem helps most.

You should hear back within a week. Fixes ship as a new signed release, and the reporter is credited unless they prefer otherwise.

## What is in scope

- The Vice Visor runner (`vodka.exe` built from this repository) and the story plugin (`ViceVisor.asi`).
- The Windows installer script and the desktop shortcut's update check.
- The release files and their signatures.

Problems in VODKA itself are best reported to the [upstream project](https://github.com/skuza-oss/vodka) as well. ViceHook, Americas Launcher and the game are separate projects.

## How releases are protected

- Every stable release carries a manifest signed with the project's release key. The installer and the desktop shortcut check that signature and the hash of each file before replacing anything.
- The trusted public key lives in `launcher/ReleaseKey.xml`. The private key never leaves the maintainer's PC and is never in this repository.
- Updates come only from published stable releases, never from a branch.
- Releases contain no game files, no ViceHook binaries and no private keys.

## Supported versions

Only the latest stable release receives fixes.
