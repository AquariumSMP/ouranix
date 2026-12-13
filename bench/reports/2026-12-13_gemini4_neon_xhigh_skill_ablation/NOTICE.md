# License Boundary & Third-Party Asset Notice (`images/`)

This directory (`bench/reports/2026-12-13_gemini4_neon_xhigh_skill_ablation/`) separates code/metrics/schematics from visual evaluation screenshots:

1. **Metrics, Report Text & `.litematic` Artifacts (`README.md`, `metrics.json`, `litematics/*.litematic`)**:
   - Covered by the repository's [`bench/LICENSE`](../../LICENSE) (MIT exception) and [`LICENSE-EXCEPTIONS.md`](../../../LICENSE-EXCEPTIONS.md).
2. **Rendered Evaluation Screenshots (`images/*.webp`) — Excluded from MIT / AGPL**:
   - All 22 `.webp` files in `images/` are **pure Ouranix 3D rendered screenshots** provided solely as non-commercial visual evaluation evidence of the benchmarked builds.
   - Because these evaluation renders were captured on the author's local workstation using vanilla Minecraft textures extracted locally from an official `client.jar`, the rendered screenshots in `images/*.webp` are **explicitly excluded from `bench/LICENSE` (MIT) and the main repository AGPL-3.0 license**.
   - **Zero raw Mojang game assets or texture sheets** (`client.jar`, `atlas.png`, or individual block sprites) are stored or redistributed in this repository. All underlying Minecraft visual trademarks and block textures depicted within screenshots remain the property of Mojang AB / Microsoft, referenced for non-commercial community evaluation under the Minecraft Usage Guidelines.
3. **Zero Third-Party Reference Photographs Redistributed**:
   - **No Wikimedia Commons or third-party photographs** (including `CC BY 2.5` or `CC BY-SA 4.0` images or alpha-blend overlays derived from them) are stored in this repository.
   - Reference photographs used during the Round 2 and Round 4 experiments are cited strictly by external URL in [`README.md`](README.md) and [`metrics.json`](metrics.json) so anyone can download them directly from Wikimedia Commons and reproduce `ouranix_capture_camera(preset="ref_compare", ...)` locally.
