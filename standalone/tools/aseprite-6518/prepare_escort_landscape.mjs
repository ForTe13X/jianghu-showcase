import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const root = 'D:/Documents/Dev/jianghu-standalone-20260924';
const source = `${root}/docs/design/art_trials/escort_whole_region_v1/escort_landscape_2048x1152_v1.png`;
const out = `${root}/docs/design/art_trials/escort_landscape_v6/escort_landscape_v6.aseprite`;
const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-escort-landscape-source', version: '0.1.0' });

async function call(name, args = {}) {
  const response = await client.callTool({ name, arguments: args });
  if (response.isError) throw new Error(`${name}: ${JSON.stringify(response.content)}`);
  process.stdout.write(`${name}=${JSON.stringify(response.structuredContent ?? response.content)}\n`);
  return response;
}

try {
  await client.connect(transport);
  let ready = false;
  for (let attempt = 1; attempt <= 45; attempt += 1) {
    const result = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!result.isError) {
      process.stdout.write(`server_ready_attempt=${attempt}\n`);
      ready = true;
      break;
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!ready) throw new Error('Aseprite editor did not connect to isolated port 6518');
  await call('open_sprite', { path: source });
  await call('get_sprite_info');
  await call('get_layers');
  await call('save_sprite', { path: out, rename: true });
  await call('rename_layer', { name: 'Background', new_name: 'V1 roadless landscape - locked source' });
  for (const name of [
    'North forest silhouette - edit',
    'West clearing understory - edit',
    'Yard and gate ground contact - edit',
    'East worked earth - edit',
  ]) await call('add_layer', { name });
  await call('get_layers');
  await call('save_sprite');
  await call('get_sprite_info');
} finally {
  await client.close();
}
