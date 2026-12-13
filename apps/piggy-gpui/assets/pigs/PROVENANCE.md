# Pig skin art provenance

Source: dsh-piggy v0.37.3-rc.7 (`cee4545`), project-owned art.
Absolute source path:
`/zyx/agents/DSH/workspaces/dsh-piggy/code/apps/desktop/game/assets/pigs/`

Copied on 2026-12-08 for the GPUI UI rework: only `idle.png` for the seven
skins that ship with art, plus `base/piglet/idle.png` as the default pig.
The reference repo stays read-only; no files were removed or modified there.
Usage is limited to this project.

Generated skins (2026-12-08, owner approved): postman, gardener, raincoat,
painter, firefighter, musician. Each `skins/skin-<id>/PROVENANCE.md` records
the generating model (`codex/gpt-image-2`), prompt summary, post-processing
(white -> alpha, 256x256) and usage scope.

Plan A restores the same project-owned animation assets from the read-only
ARCHIVEUI01-PI-01 snapshot of dsh-piggy. The original PNGs are preserved under
`base/piglet/` (eight frames) and `forms/pig-fat/`, `forms/pig-devil/`,
`forms/pig-king/` (31 frames). The desktop also uses two original GPUI
illustrations under `scene/`, the paper box and the floating soul.

The legacy parity pass also embeds the full `forms/pig-round/` pose set, all
34 `badges/badge-pig-*.png` images, and all 100 `../fishing/fish/` images.
These are unmodified project art from the same read-only archive.
