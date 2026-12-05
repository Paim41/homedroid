<div align="center">

<img src="Homedroid-Custom-Icon.png" alt="Homedroid custom icon — green Android mascot with a silver zipper" width="160">

# Homedroid

**Turn an old Android phone into a self-hosted home server with a Unified Silver Claymorphism interface.**

A personal customization of [Homedroid by Sudipta Goswami](https://github.com/sudiptacmd/homedroid), bringing a cohesive visual identity to the Android app, web dashboard and desktop companion while retaining the original server platform.

[![Android](https://img.shields.io/badge/Android-10%2B-303944?style=flat-square)](#requirements--limitations)
[![Theme](https://img.shields.io/badge/Theme-Silver%20Claymorphism-C3CAD3?style=flat-square&labelColor=303944)](#interface--design)
[![Custom version](https://img.shields.io/badge/Custom-v2.0.1-303944?style=flat-square)](#project-status)
[![Build](https://img.shields.io/github/actions/workflow/status/Paim41/homedroid/build.yml?branch=custom-icon-clay-v1&style=flat-square&label=Build)](https://github.com/Paim41/homedroid/actions/workflows/build.yml)
[![No root](https://img.shields.io/badge/Root-Not%20required-3DDC84?style=flat-square&labelColor=303944)](#run-on-android)
[![License](https://img.shields.io/badge/License-GPL--3.0-303944?style=flat-square)](LICENSE)

**[Download APK](#download-apk) · [Desktop Companion](#homedroid-desktop) · [Services](#services--default-ports) · [Documentation](#documentation)**

</div>

---

## Overview

**Homedroid** turns an unused Android phone into a practical home server for media streaming, file storage, photo backup, web hosting, local AI and home automation. It also doubles as a wireless webcam, standby clock and programmable MacroPads deck.

This fork focuses on visual customization and build maintenance. The Android-native interface, embedded web dashboard and Windows Desktop Companion share a Silver Claymorphism design language. The original Kotlin application, native service architecture, Alpine/proot environment and Rust companion remain the foundation.

No root or Termux is required. Install the APK, start the server, and manage your services through the control panel. Modules and AI models are downloaded separately as needed.

## Highlights

- **Unified Silver Claymorphism** — soft silver and platinum surfaces, graphite dark mode, restrained shadows, rounded cards, compact badges and refined controls across the three interfaces.
- **Custom Homedroid identity** — a glossy green Android mascot with a metallic silver zipper and a white rounded-square tile, used for the launcher, web favicon and Windows application icon.
- **Home server & NAS** — manage files, USB drives, microSD cards, SSH/SFTP, Syncthing and hosted websites.
- **Personal media server** — Jellyfin, Immich and optional media automation modules. Media must come from sources you are authorized to access; no movie or TV catalogue is bundled.
- **Local AI & MCP** — llama.cpp with compatible GGUF models, an OpenAI-compatible local API, optional cloud services and token-protected assistant tools.
- **Home automation & networking** — Home Assistant, MQTT, DNS filtering, Wake on LAN, network diagnostics and phone clusters.
- **Desktop tools** — wireless webcam, MacroPads, camera presets and Dock mode, retaining the original controls and pairing behavior.
- **Permanent APK signing** — the custom Android build uses its own signing certificate and verifies it before uploading the artifact.

## What's new

| Custom version | Changes |
| --- | --- |
| **V2.0.1** | Restored the matching upstream Local AI runtime manifest; added runtime SHA-256 checks, permanent APK signing and post-build certificate verification; made Windows builds optional. |
| **V2.0** | Unified Silver Claymorphism across Android, the web dashboard and Windows Desktop Companion. |
| **V1.0** | Custom launcher/identity assets and global Soft Claymorphism badges, chips and status pills in the web dashboard. |

> **Upstream base:** This customization is based on Homedroid `v0.9.8.1-beta`, which adds LAN guest discovery for Direct Share. See the [upstream release notes](docs/releases/v0.9.8.1-beta.md) and [CHANGELOG](CHANGELOG.md) for the original project's changes. Custom version labels are separate from the upstream Android version.

## Download APK

**[Download Homedroid Custom V2.0.1 — ARM64 APK artifact](https://github.com/Paim41/homedroid/actions/runs/47530896560)**

[Build workflow](https://github.com/Paim41/homedroid/actions/workflows/build.yml) · [All workflow runs](https://github.com/Paim41/homedroid/actions) · [GitHub Releases](https://github.com/Paim41/homedroid/releases)

Open the successful Build #4 run, find **Artifacts**, download `homedroid-apks`, and extract the ZIP:

| File | Purpose |
| --- | --- |
| `app-arm64-v8a-release.apk` | Custom Android application for ARM64 devices |
| `app-arm64-v8a-release.apk.sha256` | SHA-256 checksum of the APK |

This is a **permanently signed custom test build**, not a claim of a stable production release. The known download is a GitHub Actions artifact, not a published release asset. Artifacts may expire (the custom workflow retains them for 14 days); if unavailable, run the workflow again with authorized access to the signing environment.

Verify the APK before installation. In Windows PowerShell, from the extracted folder:

```powershell
Get-FileHash .\app-arm64-v8a-release.apk -Algorithm SHA256
Get-Content .\app-arm64-v8a-release.apk.sha256
```

The hashes must match. On a machine with Android SDK build tools, use `apksigner verify --verbose --print-certs` to inspect the signing certificate as well.

> **Signing and updates:** The custom signing certificate differs from the upstream official certificate and may differ from earlier debug builds. Back up app data before migration. Do not uninstall an existing installation simply to force an update. Future custom updates require the same signing key, application ID and compatible Android version code.

For unmodified official builds and additional architectures, visit the [upstream v0.9.8.1-beta release](https://github.com/sudiptacmd/homedroid/releases/tag/v0.9.8.1-beta). Those downloads are not the Silver Claymorphism custom edition.

## Run on Android

1. Download and verify the ARM64 APK using the instructions above.
2. Install it on a compatible Android device. Allow installation from the selected file manager or browser if Android requests permission.
3. Open **Homedroid** and tap **Start server**.
4. Use **Dashboard login** to obtain the dashboard password, then tap **Open control panel** or open the server address in a browser.
5. Allow the appropriate background/battery settings and enable only the modules you need.

The control panel on the host phone uses:

```text
http://127.0.0.1:8800
```

To access it from another device on the same trusted network, use the host's current LAN IPv4 address:

```text
http://<PHONE-LAN-IP>:8800
```

Both devices must be able to communicate over the network. Guest Wi-Fi isolation, firewalls or other network restrictions can prevent access. Use Tailscale or an appropriately configured encrypted tunnel for remote access instead of exposing an unencrypted dashboard directly to the internet.

## Interface & design

The **Unified Silver Claymorphism** design combines cool neutral surfaces, gentle depth, compact capsules and readable controls. Semantic colors for running, warning and error states remain meaningful. The existing navigation, layouts and server functionality are retained.

<div align="center">

![Silver](https://img.shields.io/badge/Silver-E4E8ED-E4E8ED?style=flat-square&labelColor=303944)
![Platinum](https://img.shields.io/badge/Platinum-F1F3F6-F1F3F6?style=flat-square&labelColor=303944)
![Graphite](https://img.shields.io/badge/Graphite-1B222B-1B222B?style=flat-square&labelColor=303944)
![Android green](https://img.shields.io/badge/Android-3DDC84-3DDC84?style=flat-square&labelColor=303944)

</div>

*Reference palette for the customization; actual colors vary by theme, dynamic Android accents and semantic state.*

| Interface | Design & purpose |
| --- | --- |
| **Android App** | Native server overview, app library, settings and tools with Soft Silver Claymorphism. Dynamic accent selection and OLED mode are retained. |
| **Web Dashboard** | Silver and graphite surfaces, raised cards, compact badges and responsive controls; served on port `8800` from the APK. |
| **Desktop Companion** | Dark Silver Claymorphism, refined camera panels, status pills, buttons and inputs; served locally on port `8891`. |

The dashboard retains its theme and layout options, widget customization and keyboard navigation. The Android app retains the original navigation hierarchy and permissions. Third-party service branding remains separate from the custom Homedroid icon.

### Preview

Custom screenshots and recordings can be added here once they are captured and committed. The existing [upstream screenshots](docs/screenshots/) and [original project tour](https://homedroid.seltiv.com/#tour) demonstrate Homedroid's features, but do not represent this fork's updated visual design.

## Services & default ports

The following are inherited Homedroid capabilities. Modules are optional and may require additional downloads, storage, permissions or configuration. The table is not a claim that every service has been individually tested on this fork.

| Service | Purpose | Default port |
| --- | --- | --- |
| Dashboard | Server vitals, modules, files, settings and terminal | `8800` |
| SSH & SFTP | Public-key shell access and file transfers | `8022` (configurable) |
| Caddy | Web hosting and deployed sites | `8080` |
| Jellyfin | Personal media library and streaming | `8096` |
| Immich | Photo/video backup; machine learning disabled | `2283` |
| qBittorrent | Media downloads | `8081` |
| aria2 | Lightweight download client | `6800` |
| Prowlarr / Cloudflare solver | Indexer management / browser-check helper | `9696` / `8191` |
| Radarr / Sonarr | Movie / TV library automation | `7878` / `8989` |
| Jellyseerr (Seerr) | Media discovery and requests | `5055` |
| Home Assistant | Smart home integrations | `8123` |
| Eclipse Mosquitto | Authenticated MQTT broker | `18830` |
| IPCam | Camera streaming, captures and motion clips | `8800` |
| Local AI | llama.cpp chat and OpenAI-compatible API (`/v1`) | `8090` |
| AdGuard Home | DNS filtering and query logs | UI `3000`, DNS `1053` |
| Network tools / Wake on LAN | Diagnostics and remote computer wake-up | `8800` |
| Cluster | Paired phones and service/file management over mutual TLS | `8801` |
| MCP server | Token-protected assistant tools, off by default | `8800/mcp` |
| Stalwart Mail | Self-hosted mail services and administration | `2525`, `2587`, `4650`, `9930`, `8825` |
| Syncthing | Peer-to-peer folder synchronization | UI `8384`, sync `22000`, discovery `21027` |
| Vaultwarden | Self-hosted Bitwarden-compatible password manager | `8000` |
| Wi-Fi repeater | HTTP, PAC and SOCKS5 proxies | `8282`, `8283`, `8284` |
| Tailscale / Cloudflare Tunnel | Private / public remote access | Service-dependent |

Only enable services you actually need. Homedroid supervises enabled processes through a foreground service, with optional start-on-boot. See the [original documentation](https://github.com/sudiptacmd/homedroid/blob/v0.9.8.1-beta/README.md) for detailed module memory estimates and setup instructions.

## Media, storage & Direct Share

- **Jellyfin:** upload your own media to the shared Media folder and configure libraries. Optional qBittorrent, Prowlarr, Radarr, Sonarr and Seerr modules can organize authorized downloads. Direct Play is preferable on a phone; hardware transcoding is encode-side only where supported, while decoding and other processing can still use the CPU.
- **Storage:** use Files or SFTP to access supported USB drives, microSD cards and internal storage. Removable storage permissions and app-owned directory behavior depend on the Android version. Back up important files before uninstalling or moving storage.
- **Direct Share:** open `http://<PHONE-LAN-IP>:8800/share/` on both devices, choose a discovered peer, and accept the transfer. WebRTC encrypts the transfer; plain HTTP does not authenticate the page or pairing identity. Use a trusted network or HTTPS.
- **Sync & backup:** Syncthing provides peer-to-peer folder synchronization; Immich supports photo/video backup with machine learning disabled.

See the [media automation guide](docs/guides/media-automation.md) for setup details.

## Local AI, MCP & deployment

V2.0.1 restores the upstream `llama-runtime.json` manifest for the matching `v0.9.8.1-beta` release. The ARM64 llama.cpp runtime is downloaded separately from upstream and verified against its original SHA-256 and size. Model files are not bundled.

- **Local AI:** install a compatible GGUF model on a supported 64-bit phone. CPU/GPU support, memory needs and inference speed depend on hardware and drivers. The local keyed API is available at `http://<PHONE-LAN-IP>:8090/v1` when configured.
- **Cloud AI:** optional provider integrations send requests to the selected service; review the provider's privacy and pricing terms before use.
- **MCP:** disabled by default; use its separate token and enable write access only when necessary. See the [MCP guide](docs/guides/mcp.md).
- **Web deployment:** host static sites or compatible Node.js, Python, Go, PHP, Bun and Deno applications; see [deployment hooks and pipelines](docs/guides/deploy-hooks.md). Cluster load balancing has upstream emulator verification, not a guarantee of physical-device failover.

Build-time runtime and manifest verification passed. Successful on-device model download and inference still need explicit runtime confirmation before claiming full Local AI feature parity.

## Homedroid Desktop

The Rust Desktop Companion connects the server phone to a computer for wireless webcam streaming and MacroPads actions.

**[Download the custom Windows Desktop Companion](https://github.com/Paim41/homedroid/actions/workflows/build.yml)**

For the V2.0 Windows build, use successful **Build #1** if its artifact is still available, or run the current **Build** workflow with **Also build Windows Desktop Companion** checked. Download and extract `homedroid-desktop-windows-x64`.

| File | Purpose |
| --- | --- |
| `homedroid-desktop.exe` | Windows x64 companion |
| `homedroid_vcam.dll` | Windows virtual camera component |

Keep both files in the same directory. Run the EXE to open:

```text
http://127.0.0.1:8891
```

Pair with the phone using its current server address and pairing code. Enable Desktop webcam access on the phone first and stop IPCam before starting the webcam, since both need exclusive camera access.

For the Windows 11 virtual camera, run the following once as administrator if registration is required:

```powershell
.\homedroid-desktop.exe install-camera
```

This modifies Windows camera registration. Keep the original installation and configuration available for rollback. Windows 10 and macOS can use OBS Virtual Camera with the companion's local stream; Linux uses the upstream v4l2loopback approach. These other platforms have not been built as part of this custom Windows workflow.

MacroPads supports hotkeys, media controls, app launches, URLs and sequences. **Allow commands** must be enabled explicitly on the computer before shell commands are accepted. Pair only trusted devices. See [Desktop setup and permissions](desktop/README.md) and the [MacroPads guide](docs/guides/macropads.md).

## Build from source

The custom workflow uses GitHub-hosted runners for Android ARM64 and an optional Windows x64 companion. The upstream native build process is retained.

1. Open [Actions → Build](https://github.com/Paim41/homedroid/actions/workflows/build.yml).
2. Choose **Run workflow**, select `custom-icon-clay-v1`, and leave the Windows option unchecked for an Android-only build.
3. Ensure the `homedroid-signing` environment and its required secrets are configured by the repository owner. The APK job fails if signing or verification fails.
4. Run the workflow. Confirm that `checks` and `apk` succeed; `desktop-windows` is skipped when not requested.
5. Download the artifact and verify its APK checksum and signing certificate before installation.

The workflow is intentionally restricted to this repository and branch. Fork maintainers must review those guards, environment restrictions and certificate checks before adapting it to another repository. Never commit private signing keys, keystore passwords, tokens or personal configuration. See [build.yml](.github/workflows/build.yml) for the exact steps.

Local development uses the upstream JDK, Go, Android SDK/NDK and Rust toolchains as applicable. Refer to the [upstream building instructions](https://github.com/sudiptacmd/homedroid/blob/v0.9.8.1-beta/README.md#building) and [Desktop README](desktop/README.md). The custom runtime manifest must remain matched to the declared upstream version and runtime archive when rebasing or updating.

## Requirements & limitations

| Requirement | Notes |
| --- | --- |
| Android | Android 10+; ARM64 device required for this custom APK |
| Memory | 4 GB is a practical starting point for several media services; 6 GB or more is recommended for Immich or local AI, according to upstream guidance |
| Storage | Allow room for native services, media, databases and separately downloaded AI models |
| Network | Trusted LAN or an encrypted remote-access tunnel |
| Root / Termux | Not required |

Homedroid runs Linux applications in Alpine under proot, not a full Docker daemon. Hardware access and some system-call-heavy operations are limited. Android background restrictions can stop services. Keep the phone ventilated, monitor temperature, use a healthy battery and use a manufacturer charge limit when available. Do not operate a damaged or swollen battery.

Local HTTP is unencrypted. Protect dashboard credentials, use SSH public-key authentication, keep MCP write access and desktop command execution disabled unless needed, and pair only trusted devices. See the upstream [security review](docs/SECURITY-REVIEW-0.9.0.md) and [Desktop security notes](desktop/README.md#security-notes).

## Project status

| Item | Status |
| --- | --- |
| Custom repository | [`Paim41/homedroid`](https://github.com/Paim41/homedroid) |
| Custom branch | [`custom-icon-clay-v1`](https://github.com/Paim41/homedroid/tree/custom-icon-clay-v1) |
| Upstream base / Android version | `v0.9.8.1-beta` / `0.9.8.1-beta` (version code `9081`) |
| Custom Android build | V2.0.1 — [Build #4](https://github.com/Paim41/homedroid/actions/runs/47530896560), successful checks, APK compilation and artifact upload |
| Custom Windows build | V2.0 — Build #1 succeeded; retained for V2.0.1 |
| APK signing | Permanent custom certificate; verified in the successful workflow |
| Local AI | Official runtime metadata and SHA-256 verified during build; on-device inference not yet independently confirmed |
| Runtime QA | Desktop functionality reported working by the maintainer; full feature parity across all modules and devices remains unverified |

GitHub Actions success confirms the configured build and verification jobs passed. It does not prove that every module, device, external service or network configuration works. Custom version labels are used for project tracking and do not replace the upstream Android `versionName` used by the runtime download mechanism.

## Documentation

| Document | What it covers |
| --- | --- |
| [Upstream README (base release)](https://github.com/sudiptacmd/homedroid/blob/v0.9.8.1-beta/README.md) | Original setup, detailed module descriptions, downloads and resource estimates |
| [Changelog](CHANGELOG.md) | Original Homedroid release history |
| [Base release notes](docs/releases/v0.9.8.1-beta.md) | Upstream 0.9.8.1 beta changes |
| [Architecture](docs/architecture.svg) | Android, native services, Alpine apps and dashboard architecture |
| [Desktop setup](desktop/README.md) | Pairing, camera registration, platform requirements and permissions |
| [Desktop protocol](docs/desktop-protocol.md) | Companion communication protocol |
| [Media automation](docs/guides/media-automation.md) | Jellyfin and optional media management modules |
| [MacroPads](docs/guides/macropads.md) | Button editing, profiles, pairing and actions |
| [MCP](docs/guides/mcp.md) | Assistant integration and access controls |
| [Deploy hooks](docs/guides/deploy-hooks.md) | Deployment pipelines and CI integration |
| [Mail server](docs/guides/mail.md) | Domain, DNS and mail setup |
| [Wi-Fi repeater](docs/guides/wifi-repeater.md) | Proxy-based network sharing |
| [Vaultwarden](docs/guides/vaultwarden.md) | Self-hosted password management |
| [Localization](docs/i18n.md) | Translation coverage and rules |
| [Security review](docs/SECURITY-REVIEW-0.9.0.md) | Upstream security considerations |
| [Contributing](CONTRIBUTING.md) | Contribution guidelines |
| [Build workflow](.github/workflows/build.yml) | Custom cloud build, signing and verification |

Original project resources: [Website](https://homedroid.seltiv.com/) · [Video guides](https://homedroid.seltiv.com/guides/) · [Upstream releases](https://github.com/sudiptacmd/homedroid/releases)

## Designed by Paim

Custom Homedroid icon, Silver Claymorphism visual direction and custom build maintenance by **Paim**. This credit applies to the customization, not authorship of the original Homedroid platform.

[LinkedIn](https://www.linkedin.com/in/paim41/) · [GitHub](https://github.com/Paim41/) · [Email](mailto:sakacomel@gmail.com)

## Open source & acknowledgement

Homedroid Custom is a **fork/customization** of [**Homedroid by Sudipta Goswami and contributors**](https://github.com/sudiptacmd/homedroid). The original Homedroid and Homedroid Desktop are licensed under the **GNU General Public License v3.0**. Original contributions, copyright, licensing and applicable third-party notices remain credited.

See [LICENSE](LICENSE) and [THIRD_PARTY.md](THIRD_PARTY.md). The upstream media walkthrough uses Blender Foundation open movies (*Sintel*, *Big Buck Bunny*, *Elephants Dream* and *Tears of Steel*), © Blender Foundation, [CC BY](https://creativecommons.org/licenses/by/3.0/).

The upstream README is preserved as a reference through its [base-release link](https://github.com/sudiptacmd/homedroid/blob/v0.9.8.1-beta/README.md). Its download addresses refer to original upstream software, not this custom edition.

---

<div align="center">

**Homedroid · Unified Silver Claymorphism**

*Designed by Paim · Based on Homedroid by Sudipta Goswami*

</div>
