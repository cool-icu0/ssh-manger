export interface McpTool {
  name: string;
  description: string;
  input_schema: Record<string, unknown>;
}

export interface McpPrompt {
  name: string;
  description: string;
  arguments: McpPromptArgument[] | null;
}

export interface McpPromptArgument {
  name: string;
  description: string;
  required: boolean;
}

export interface McpResource {
  uri: string;
  name: string;
  description: string;
  mime_type: string | null;
}

export interface JsonRpcRequest {
  jsonrpc: string;
  id: number | string | null;
  method: string;
  params: Record<string, unknown> | null;
}

export interface JsonRpcResponse {
  jsonrpc: string;
  id: number | string | null;
  result: Record<string, unknown> | null;
  error: JsonRpcError | null;
}

export interface JsonRpcError {
  code: number;
  message: string;
  data: unknown;
}

export interface McpToolResult {
  content: McpContent[];
  is_error: boolean;
}

export interface McpContent {
  type: string;
  text: string;
}
