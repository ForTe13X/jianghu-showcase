# V79 PixelLab source trial and asset contract

The V79 macro block needed a second bamboo silhouette at approximately 256×192 native world pixels, high top-down view, transparent padding, muted olive/jade/charcoal palette, and no terrain baked into the movable vegetation sprite. The existing `dense_bamboo.png` (256×192, PixelLab job `c83f0cbd-6142-4ff4-af8a-e9ce45694a10`, SHA-256 `FBDFB4C79C8B33B3F7B5B2C22D3380D13D3C6B7660A2FEDC48A55B0E62E63C40`) supplied the style and pixel-density reference. `source/dense_bamboo_reference_192.png` is a nearest-neighbor 192×144 reduction centered in a transparent 192×192 context for the Map Object tool's 192×192 maximum inpainting size; it is a generation reference, not runtime art (SHA-256 `017796D5CC5534C6155F600C4A132A4C8F8506B136370EA7C58C8FCD121203B5`).

Two representative PixelLab generations failed this contract and are not mounted in Godot:

| Trial | PixelLab ID | Settings | Review |
| --- | --- | --- | --- |
| PixFlux variation | job `0301d636-46d5-4560-945b-b53f8bffed81`, asset `c6bea76a-d48b-5099-b056-fd6543f5ce8b` | 256×192, high top-down, seed 260979, reference as init at strength 50 and forced palette, requested transparent | `source/pixflux_fan_rejected.png`: all pixels opaque; small fan of leaves rather than a bamboo grove mass. |
| Map Object variation | object `a0c20c09-0406-45c8-b73f-770441f399a1` | 192×192, high top-down, accepted bamboo context, oval 90% style matching | `source/map_object_disk_rejected.png`: transparent, but includes a bright circular ground disk and mismatched canopy color/view. |

Rejected PNG SHA-256: PixFlux `1F6C9A60C68FDC0A823562FBC3E7BA7F092496FF2F94702246EE7F35D5ADD153`; Map Object `E94EB0C1E904B1263B3B05DA291BE68C7121B8ED76781FD18FCAF09C41B031FA`.

The PixelLab account reported four remaining generations before these calls and two after. A Pro Flash object request was rejected before generation because it required nine generations. No generated V79 trial was accepted as production art. The runtime V79 block reuses the already present PixelLab dense, edge and lateral bamboo sprites and grass tuft, each as separate Godot scene instances over a feathered material mesh. This follows the cookbook's representative-asset review gate: do not scale a failed style or baked-ground object through the forest.
