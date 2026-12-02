# Corona EX image processor

`wasm_image_v1` takes a JSON pixel parameter with `cols: 4`, `rows: 4`, and
`order`, a 16-element destination-to-source permutation. The public reader places
that permutation in the original image URL. See the [source port notes](../../sources/coronaex-ja/README.md).

The guest keeps one RGBA scanline. The host owns the input and output bitmaps.
