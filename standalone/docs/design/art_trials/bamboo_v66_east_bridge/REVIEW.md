# V66 east forest bridge rejection

`east_forest_bridge_v66.gd` tried to extend dark forest ground from the district toward the northeast field with a Bézier-sampled Polygon2D and an existing PixelLab understory texture. Godot MCP Pro compiled the script and both local and macro Godot previews rendered.

The local screenshot `east_bridge_preview_v66.png` (SHA-256 `1FE2A005A501A8B7D5795B967CBDCCCC31D42AC893616E40874C72BAAE079B11`) shows that the enlarged translucent polygon still has a visible hard boundary. The macro view makes the painted island larger rather than joining material ownership. **Reject V66 for normal gameplay.** No scene asset outside this trial was changed. The next candidate separates road and water from the baked district floor so the whole map can share one ground layer.
