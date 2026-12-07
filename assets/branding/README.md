# Branding assets

Source SVGs for the AXVORA identity. Edit the SVG, not the PNG exports.

| File | Purpose |
| :--- | :--- |
| `axvora-mark.svg` | Square mark on the ink tile (avatar, favicon source) |
| `axvora-logo.svg` | Horizontal lockup for light backgrounds |
| `axvora-social-preview.svg` | GitHub social preview, 1280 × 640 |

## Palette

| Token | Value |
| :--- | :--- |
| Ink | `#0A0E13` |
| Paper | `#F4F7FA` |
| Accent | `#F0A32B` |
| Muted | `#5E6C7B` |

## Export

```sh
rsvg-convert -w 512 -h 512 axvora-mark.svg -o axvora-mark.png
rsvg-convert -w 1280 -h 640 axvora-social-preview.svg -o axvora-social-preview.png
```

The wordmark uses a system font stack. Convert the text to outlines before
using it as a final brand asset.
