# Shin-chan public SpeedBinb F processor

This independent Apache-2.0 processor restores the public F-format image tiles
used by the anonymous legacy reader at manga-shinchan.com. It does not request
content, authenticate, obtain credentials, or change the guest page range.

Protocol reference: Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`,
`lib/speedbinb/src/keiyoushi/lib/speedbinb/descrambler/PtBinbDescrambler.kt`.
The source negotiates only the verified `=8-8-4-...` / `=8-8+4-...` key pair.
The decoder validates key lengths, indices, bijections and rectangle bounds;
unsupported formats fail closed. Padding is removed exactly as in the public
reader. Small unpermuted images preserve the reference's minimum-size rule.

The standard build embeds this WASM in the ordinary source.wasm custom section
`koma.image-processor.v1`; no external image service is used. Guest memory stays
within the existing 8 MiB processor limit by copying one RGBA row at a time.

Final-package verification extracts that exact section, executes its koma_image
ABI on real downloaded JPEGs, and compares every RGBA byte and output dimension
with an independent Pillow implementation. See `dist/wave-40/verification.json`
and `evidence/pixel_host.py`. Existing image processors are unchanged.
