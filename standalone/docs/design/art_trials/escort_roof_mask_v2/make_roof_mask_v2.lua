-- Run through the isolated Aseprite MCP Pro instance on port 6518.
-- Requires the approved courtyard and V24 mask to be open in that order.
-- This makes a NEW 688x384 sprite; it never writes either input.
local source_sprite = nil
local old_mask_sprite = nil
for _, sprite in ipairs(app.sprites) do
  if string.find(sprite.filename, 'escort_yard_wilderness_688x384.png', 1, true) then
    source_sprite = sprite
  elseif string.find(sprite.filename, 'ESCORT_NORTH_ROOF_MATTE.png', 1, true) then
    old_mask_sprite = sprite
  end
end
assert(source_sprite and old_mask_sprite, 'source and V24 mask must be open')
assert(source_sprite.width == 688 and source_sprite.height == 384)
assert(old_mask_sprite.width == 688 and old_mask_sprite.height == 384)

local source = source_sprite.cels[1].image
local old_mask = old_mask_sprite.cels[1].image
local pc = app.pixelColor
local new_mask = Image(688, 384, ColorMode.RGB)
local white = pc.rgba(255, 255, 255, 255)
local black = pc.rgba(0, 0, 0, 255)
local inherited_count = 0
local added_count = 0
local added_other_colors = 0

for y = 0, 383 do
  for x = 0, 687 do
    local old_pixel = old_mask:getPixel(x, y)
    local inherited = pc.rgbaR(old_pixel) == 255
    local source_pixel = source:getPixel(x, y)
    local r = pc.rgbaR(source_pixel)
    local g = pc.rgbaG(source_pixel)
    local b = pc.rgbaB(source_pixel)
    local source_sky = (r == 0x99 and g == 0xA4 and b == 0xAC) or
                       (r == 0x88 and g == 0x92 and b == 0x97)
    -- Upper background only. The broader wing roofs and all yard rows stay
    -- under V24's conservative authority; the new opening tracks sky pixels.
    local upper_background = (y <= 43) or
                             (y <= 71 and x >= 205 and x <= 485)
    local added = (not inherited) and upper_background and source_sky
    new_mask:drawPixel(x, y, (inherited or added) and white or black)
    if inherited then inherited_count = inherited_count + 1 end
    if added then
      added_count = added_count + 1
      if not source_sky then added_other_colors = added_other_colors + 1 end
    end
  end
end

local mask_sprite = Sprite(688, 384, ColorMode.RGB)
mask_sprite.layers[1].name = 'source-coordinate roof background mask v2'
mask_sprite:newCel(mask_sprite.layers[1], 1, new_mask, Point(0, 0))
return {
  source = source_sprite.filename,
  inherited_white = inherited_count,
  added_sky_white = added_count,
  added_other_colors = added_other_colors,
  total_white = inherited_count + added_count,
  width = mask_sprite.width,
  height = mask_sprite.height
}
