import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({ command: 'D:\\Program Files\\nodejs\\node.exe', args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'], env: { ...process.env, ASEPRITE_MCP_PORT: '6518' } });
const client = new Client({ name: 'jianghu-roof-scan', version: '0.1.0' });
const source = 'D:/Documents/Dev/jianghu-standalone-20260924/labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png';
const code = `
local img = app.activeSprite.cels[1].image
local pc = app.pixelColor
local areas = {
  {name='left_gap',x0=220,x1=269,y0=0,y1=65},
  {name='right_gap',x0=418,x1=469,y0=0,y1=65},
  {name='roof_core',x0=275,x1=412,y0=8,y1=55},
  {name='left_wing',x0=75,x1=235,y0=20,y1=85},
  {name='right_wing',x0=470,x1=625,y0=20,y1=85},
}
local out = {}
for _, area in ipairs(areas) do
  local hist = {}
  for y = area.y0, area.y1 do
    for x = area.x0, area.x1 do
      local p = img:getPixel(x,y)
      local key = string.format('%02x%02x%02x',pc.rgbaR(p),pc.rgbaG(p),pc.rgbaB(p))
      hist[key] = (hist[key] or 0) + 1
    end
  end
  out[#out+1] = {name=area.name,hist=hist}
end
return {areas = out}
`;
async function call(name, args = {}) { const r = await client.callTool({ name, arguments: args }); if (r.isError) throw Error(`${name}: ${JSON.stringify(r)}`); process.stdout.write(`${name}=${JSON.stringify(r)}\n`); }
try {
  await client.connect(transport);
  let ready = false;
  for (let i = 0; i < 45; i++) { const r = await client.callTool({ name: 'get_server_info', arguments: {} }); if (!r.isError) { ready = true; break; } await new Promise(resolve => setTimeout(resolve, 1000)); }
  if (!ready) throw Error('Aseprite 6518 unavailable');
  await call('open_sprite', { path: source });
  await call('execute_script', { code });
  await call('close_sprite');
} finally { await client.close(); }
