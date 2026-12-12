import { Client } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/index.js';
import { StdioClientTransport } from 'file:///D:/Documents/Dev/aseprite/aseprite-mcp-pro-v1.2.2/server/node_modules/@modelcontextprotocol/sdk/dist/esm/client/stdio.js';

const transport = new StdioClientTransport({
  command: 'D:\\Program Files\\nodejs\\node.exe',
  args: ['D:\\Documents\\Dev\\aseprite\\aseprite-mcp-pro-v1.2.2\\server\\build\\index.js'],
  env: { ...process.env, ASEPRITE_MCP_PORT: '6518' },
});
const client = new Client({ name: 'jianghu-aseprite-smoke', version: '0.1.0' });

try {
  await client.connect(transport);
  let connected = false;
  for (let attempt = 1; attempt <= 30; attempt += 1) {
    const result = await client.callTool({ name: 'get_server_info', arguments: {} });
    if (!result.isError) {
      process.stdout.write(JSON.stringify({ attempt, result }) + '\n');
      connected = true;
      break;
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  if (!connected) {
    process.stderr.write('Aseprite did not connect to task-local MCP within 30 seconds.\n');
    process.exitCode = 1;
  }
} finally {
  await client.close();
}
