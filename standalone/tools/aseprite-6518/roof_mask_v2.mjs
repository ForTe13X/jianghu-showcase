import { readFileSync } from 'node:fs';
import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const root = 'D:/Documents/Dev/jianghu-standalone-20260924/';
const dir = root + 'docs/design/art_trials/escort_roof_mask_v2/';
const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-roof-mask-v2', version: '0.1.0' });
const call = async (name, args = {}) => {
  const result = await client.callTool({ name, arguments: args });
  process.stdout.write(`${name}=${JSON.stringify(result)}\n`);
  if (result.isError) throw new Error(`${name} failed`);
  return result;
};

try {
  await client.connect(transport);
  let ready = false;
  for (let attempt = 1; attempt <= 45; attempt += 1) {
    const result = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!result.isError) { ready = true; process.stdout.write(`ready_attempt=${attempt}\n`); break; }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!ready) throw new Error('Aseprite did not reconnect to port 6518');
  await call('open_sprite', { path: root + 'labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png' });
  await call('open_sprite', { path: root + 'docs/design/art_trials/escort_v1_macro/ESCORT_NORTH_ROOF_MATTE.png' });
  await call('execute_script', { code: readFileSync(dir + 'make_roof_mask_v2.lua', 'utf8') });
  await call('export_png', { path: dir + 'ESCORT_NORTH_ROOF_MATTE_V2.png', frame: 1 });
  await call('save_sprite', { path: dir + 'ESCORT_NORTH_ROOF_MATTE_V2.aseprite', rename: true });
  await call('execute_script', { code: readFileSync(dir + 'make_roof_cutout_v2.lua', 'utf8') });
  await call('export_png', { path: dir + 'escort_roof_cutout_v2.png', frame: 1 });
  await call('close_sprite');
  await call('close_sprite');
  await call('close_sprite');
} finally {
  await client.close();
}
