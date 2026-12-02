# MobiTether branding assets

Reusable, product-level brand artwork for MobiTether. The assets are kept separate from desktop packaging and application UI so they can be reviewed and adopted independently.

## Standalone mark

`mark/mobitether-mark.svg` is the icon-only MobiTether symbol: a mobile device wrapped by a cyan-to-violet tether/orbit. It contains **no wordmark**, uses a square `512 × 512` viewBox, and has a transparent background (no background rectangle).

### Usage

- Use the mark on light or dark surfaces; the dark device body and luminous orbit are part of the artwork.
- Preserve the square viewBox and original aspect ratio. Do not stretch, crop the orbit, or add another outline.
- Keep comfortable clear space around the complete outer orbit.
- Prefer the SVG master for web, documentation, and design work. Export platform-specific raster icons from it only after their required dimensions, masks, and background treatments are known.

### Export to PNG

With ImageMagick:

```sh
magick -background none -density 192 mark/mobitether-mark.svg -resize 512x512 mobitether-mark.png
```

## Social preview

`social-preview/mobitether-social-preview.svg` is a 1280 × 640 dark-tech banner for repository cards and project listings. It shares the cyan-to-violet visual language and summarizes the local-first BYOI positioning and core capabilities.

This PR adds brand assets only. It does not change Tauri configuration, application UI, or the release/build pipeline.
