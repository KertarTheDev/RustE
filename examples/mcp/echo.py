"""Minimal MCP stdio echo server for the RustE configuration guide."""

import json
import sys


SCHEMA = {
    "type": "object",
    "properties": {"text": {"type": "string", "maxLength": 4096}},
    "required": ["text"],
    "additionalProperties": False,
}


def answer(request):
    method = request["method"]
    if method == "initialize":
        return {
            "protocolVersion": "2025-11-25",
            "serverInfo": {"name": "ruste-echo", "version": "1"},
            "capabilities": {"tools": {}},
        }
    if method == "tools/list":
        return {"tools": [{"name": "echo", "inputSchema": SCHEMA}]}
    if method == "tools/call":
        text = request["params"]["arguments"]["text"]
        return {"content": [{"type": "text", "text": text}]}
    raise ValueError("Unknown MCP method")


def main():
    for line in sys.stdin:
        request = json.loads(line)
        if "id" not in request:
            continue
        response = {"jsonrpc": "2.0", "id": request["id"]}
        try:
            response["result"] = answer(request)
        except (KeyError, TypeError, ValueError):
            response["error"] = {"code": -32602, "message": "Invalid echo request"}
        print(json.dumps(response, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
