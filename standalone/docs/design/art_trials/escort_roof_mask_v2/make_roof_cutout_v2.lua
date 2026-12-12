-- Run through Aseprite MCP Pro after make_roof_mask_v2.lua.
-- The PNG is a diagnostic composite of original pixels plus alpha only.
local source_sprite = nil
local mask_sprite = nil
for _, sprite in ipairs(app.sprites) do
  if string.find(sprite.filename, 'escort_yard_wilderness_688x384.png', 1, true) then
    source_sprite = sprite
  elseif string.find(sprite.filename, 'ESCORT_NORTH_ROOF_MATTE_V2.aseprite', 1, true) then
    mask_sprite = sprite
  end
end
assert(source_sprite and mask_sprite, 'approved source and new editable mask must be open')
local source = source_sprite.cels[1].image
local mask = mask_sprite.cels[1].image
local pc = app.pixelColor
local out_img = Image(688, 384, ColorMode.RGB)
local clear = pc.rgba(0, 0, 0, 0)
local preserved = 0
local transparent = 0
for y = 0, 383 do
  for x = 0, 687 do
    if pc.rgbaR(mask:getPixel(x, y)) == 255 then
      out_img:drawPixel(x, y, clear)
      transparent = transparent + 1
    else
      out_img:drawPixel(x, y, source:getPixel(x, y))
      preserved = preserved + 1
    end
  end
end
local preview = Sprite(688, 384, ColorMode.RGB)
preview.layers[1].name = 'exact protected source pixels, transparent sky only'
preview:newCel(preview.layers[1], 1, out_img, Point(0, 0))
return {preserved_pixels = preserved, transparent_pixels = transparent}
