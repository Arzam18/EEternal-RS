# Android ARM64 NEON and DotProd builds

This source adds a baseline AArch64 NEON NNUE backend and an optional runtime-dispatched DotProd layer-1 kernel.
The DotProd executable remains baseline AArch64: it checks `is_aarch64_feature_detected!("dotprod")` before calling the function compiled with `#[target_feature(enable = "neon,dotprod")]`. Unsupported devices use the NEON implementation.

## Embedded networks required

The source archive does not contain either `.bin` network because `.gitignore` excludes `*.bin`. Before building with the default `embed-nnue` feature, provide these two official files:

- `src/nnue/768x4hm-1024x2-16-32-1-s8.bin` (74,903,360 bytes)
- `src/nnue/768x4hm-512x2-16-32-1-s8.bin` (37,456,704 bytes)

The workflow accepts download URLs at manual dispatch, or you can commit the files under `src/nnue/`. The workflow checks the exact sizes before compiling. Do not substitute different networks or versions.
