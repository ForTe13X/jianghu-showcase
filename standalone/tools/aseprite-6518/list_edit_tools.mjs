import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-aseprite-edit-tools', version: '0.1.0' });
try {
  await client.connect(transport);
  const tools = (await client.listTools()).tools;
  for (const tool of tools.filter((item) => /sprite|layer|cel|pixel|draw|save|export|script|fill|selection/i.test(item.name))) {
    process.stdout.write(`${JSON.stringify({ name: tool.name, inputSchema: tool.inputSchema })}\n`);
  }
} finally {
  await client.close();
}
