# Android ARM64 NEON and DotProd builds

The current upstream source already contains the AArch64 NEON NNUE backend. This Android port keeps that implementation and adds an optional runtime-dispatched DotProd (`SDOT`) kernel for NNUE layer 1.

## Build variants

- **NEON baseline:** built for generic AArch64 / Android API 24. It uses the upstream NEON implementation and does not require the DotProd CPU extension.
- **DotProd:** also built for generic AArch64 / Android API 24. Only its NNUE layer-1 kernel is compiled with `neon,dotprod`; the engine checks `is_aarch64_feature_detected!("dotprod")` before calling it. Devices without DotProd use the upstream NEON layer-1 fallback. The new threat-input pairwise contribution is retained in both paths.

The binary is not globally compiled with `target-cpu=native` or `+dotprod`, so the DotProd artifact remains safe to launch on ordinary ARM64 devices.

## Rust toolchain

Rust 1.98.0 or newer is required for the stable AArch64 `vdotq_s32` intrinsic used by the DotProd kernel. The included workflow pins Rust 1.98.0, NDK r27c, and Android API 24.

## Embedded NNUE networks

The source archive excludes `*.bin` files. The default Android workflow downloads the two official networks from the EEternal-RS V0.4.0 release and verifies their exact sizes:

- `src/nnue/768x4hm-1024x2-16-32-1-s8.bin` — 74,903,360 bytes
- `src/nnue/768x4hm-512x2-16-32-1-s8.bin` — 37,456,704 bytes

You can instead commit the official files under `src/nnue/`, or provide alternate download URLs and SHA-256 values through `workflow_dispatch`. Do not substitute unrelated or differently-versioned networks.

## GitHub Actions artifacts

Each workflow run produces two separate artifacts, with the package version read from `Cargo.toml`:

- `EEternal-RS-Android-NEON-v<version>`
- `EEternal-RS-Android-DotProd-v<version>`

The workflow verifies the Android AArch64 ELF header, the Android dynamic linker, presence of `SDOT` in the DotProd binary, and absence of `SDOT` in the baseline binary.
