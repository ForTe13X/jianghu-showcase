# V74 forage and save interaction on the V72 candidate

`capture_bamboo_forage_v74.tscn` stages Bamboo in an isolated `user://bamboo_v74_forage_saves` save, mounts the V72 layered road/water composition with V69 forest, and approaches the district forage anchor through the normal Main-host actor and ordinary movement. The full five-route itinerary was already captured in V73; this focused driver checks the resource action without repeating that tour. The normal Bamboo scene and original checkout are unchanged.

Godot MCP Pro 1.16.0 compiled the focused script. Godot 4.6.2 Movie Maker exited 0. The driver found a ready source, reached the forage anchor, sent a physical E key event, and observed a visible committed resource receipt. `SkeletonGameState.is_valid` passed on the resulting live state; its hash changed, the tile cooldown activated, and `SaveManager.load_latest` returned the same canonical state hash. The refreshed Bamboo screen received the candidate layers before the screenshot was saved.

`forage_v74.mp4`: H.264 1280×720, 60 FPS, 184 frames, 3.07 seconds, SHA-256 `EEA616107B36F676CE93B4D04B29263865B01321F3A94E40F72C678E97B20FB9`. `forage_receipt_v74.png` was visually inspected. A bordered dark receipt panel now makes the earned resources legible against the scenery. This proves one resource commit and save agreement in an isolated scenario, not every resource site or full-game save/Continue.

An earlier V74 attempt stopped on a route sample before forage and produced no resource evidence; it was replaced with the focused driver. The remaining candidate gate includes pavilion ground/depth and wider biome interaction coverage.
