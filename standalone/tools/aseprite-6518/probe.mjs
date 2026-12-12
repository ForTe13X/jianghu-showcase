import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-aseprite-probe', version: '0.1.0' });

try {
  await client.connect(transport);
  let ready = false;
  for (let attempt = 1; attempt <= 30; attempt += 1) {
    const response = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!response.isError) {
      process.stdout.write(`server_ready_attempt=${attempt}\n`);
      ready = true;
      break;
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!ready) throw new Error('Aseprite editor did not connect to port 6518');
  const available = (await client.listTools()).tools;
  const wanted = new Set(['open_sprite', 'get_sprite_info', 'get_color_stats', 'list_open_sprites', 'close_sprite']);
  for (const tool of available.filter((item) => wanted.has(item.name))) {
    process.stdout.write(`${JSON.stringify({ name: tool.name, inputSchema: tool.inputSchema })}\n`);
  }
  const sprites = await client.callTool({ name: 'list_open_sprites', arguments: {} });
  process.stdout.write(`list_open_sprites=${JSON.stringify(sprites)}\n`);
  if (process.argv[2]) {
    const opened = await client.callTool({ name: 'open_sprite', arguments: { path: process.argv[2] } });
    process.stdout.write(`open_sprite=${JSON.stringify(opened)}\n`);
    if (opened.isError) throw new Error('Aseprite could not open the requested sprite');
    const info = await client.callTool({ name: 'get_sprite_info', arguments: {} });
    process.stdout.write(`get_sprite_info=${JSON.stringify(info)}\n`);
    const stats = await client.callTool({ name: 'get_color_stats', arguments: { scope: 'sprite' } });
    process.stdout.write(`get_color_stats=${JSON.stringify(stats)}\n`);
    const closed = await client.callTool({ name: 'close_sprite', arguments: {} });
    process.stdout.write(`close_sprite=${JSON.stringify(closed)}\n`);
  }
} finally {
  await client.close();
}
