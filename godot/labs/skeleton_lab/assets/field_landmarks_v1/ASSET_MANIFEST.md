# Native field landmark art

`grave_markers48.png` is one original PixelLab96×96 transparent sheet with four native48×48 Chinese burial-stone cells, row-major. SHA256 `d650e79ddfd97d0647cdea288debbf0338127f6edaa506755eb82878331cdb5e`. Pixels are unchanged; no concept crop, rescale, mirror or repair output is used.

| Cell origin | Ground anchor | Small physical base |
|---|---|---|
| 0,0 | 27,42 | 19,34,16,10 |
| 48,0 | 18,42 | 10,34,16,10 |
| 0,48 | 27,30 | 19,22,16,10 |
| 48,48 | 18,29 | 10,21,16,10 |

The generated source places ink at different offsets within each cell. Per-cell anchors align it with the actual ground without changing any source pixels. These bases block only the independent object, never its former grave-zone rectangle. The scene's normal depth/fade rules still apply.

[Provenance](PROVENANCE.json) retains tool/job/gallery identity, prompt/reference, source hash, provider terms and original E output. Existing native Town tree/bamboo cells and128×112 mossy outcrop retain their original asset manifests. Scene placement does not create new loot, harvest, world identities or combat height.
