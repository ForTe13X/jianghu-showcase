import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-roof-top-probe', version: '0.1.0' });
const base = 'D:/Documents/Dev/jianghu-standalone-20260924/docs/design/art_trials/escort_roof_mask_v2/';
const call = async (name, args = {}) => {
  const result = await client.callTool({ name, arguments: args });
  process.stdout.write(`${name}=${JSON.stringify(result)}\n`);
  if (result.isError) throw new Error(`${name} failed`);
};
try {
  await client.connect(transport);
  let ready = false;
  for (let attempt = 1; attempt <= 45; attempt += 1) {
    const result = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!result.isError) { ready = true; process.stdout.write(`ready_attempt=${attempt}\n`); break; }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!ready) throw new Error('Aseprite did not reconnect to 6518');
  await call('open_sprite', { path: base + 'source_inspection_copy.png' });
  await call('select_rect', { x: 190, y: 0, width: 310, height: 105 });
  await call('crop_sprite', { mode: 'selection' });
  await call('resize_sprite', { width: 1240, height: 420, method: 'nearest', scale_content: true });
  await call('export_png', { path: base + 'approved_center_roof_4x_diagnostic.png', frame: 1 });
  await call('close_sprite');
} finally {
  await client.close();
}
