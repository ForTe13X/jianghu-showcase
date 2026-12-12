import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-roof-probe', version: '0.1.0' });
const source = 'D:/Documents/Dev/jianghu-standalone-20260924/labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png';
const enlarged = 'D:/Documents/Dev/jianghu-standalone-20260924/docs/design/art_trials/escort_roof_mask_v2/approved_source_4x_diagnostic.png';
const call = async (name, args = {}) => {
  const result = await client.callTool({ name, arguments: args });
  process.stdout.write(`${name}=${JSON.stringify(result)}\n`);
  if (result.isError) throw new Error(`${name} failed`);
  return result;
};

try {
  await client.connect(transport);
  let ready = false;
  for (let attempt = 1; attempt <= 60; attempt += 1) {
    const result = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!result.isError) {
      process.stdout.write(`ready_attempt=${attempt}\n`);
      ready = true;
      break;
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!ready) throw new Error('Aseprite editor did not connect to 6518');
  await call('open_sprite', { path: source });
  await call('get_sprite_info');
  await call('export_png', { path: enlarged, frame: 1, scale: 4 });
  await call('close_sprite');
} finally {
  await client.close();
}
