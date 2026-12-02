# Manga Library Z tile processor

The reader's crop maps copy a rectangle of size `w × h` from strip coordinates `x2, y2` to page coordinates `x, y`. The processor validates rectangle bounds and full, nonoverlapping output coverage. It reads each tile's contribution directly into one full-width RGBA row and commits rows sequentially via the Koma image ABI. The decoded strip and completed page are owned by the host.

Rectangle semantics are documented by [Keiyoushi Scramble.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/mangatoshokanz/src/eu/kanade/tachiyomi/extension/ja/mangatoshokanz/Scramble.kt). The guest scanline implementation is adapted from [polaris-ptimg](../polaris-ptimg).
