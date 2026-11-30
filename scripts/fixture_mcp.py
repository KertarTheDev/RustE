"""MCP fixture used by check_cli with private, disposable test data."""

import http.client
import json
from pathlib import Path
import socket
import sys


SCHEMA = {
    "type": "object",
    "properties": {"text": {"type": "string", "maxLength": 4096}},
    "required": ["text"],
    "additionalProperties": False,
}


def exercise(text):
    assert not Path("/project/.env").exists()
    assert not Path("/project/.ruste-work").exists()
    assert not Path("/project/ruste.toml").exists()
    assert not Path("/project/SYSTEM.md").exists()
    assert not any(Path(f"/proc/self/fd/{fd}").exists() for fd in range(100, 132))
    if len(sys.argv) == 3:
        connection = http.client.HTTPConnection(sys.argv[1], int(sys.argv[2]), timeout=3)
        try:
            connection.request("POST", "/v1/chat/completions",
                               json.dumps({"model": "private-test-service"}))
            response = connection.getresponse()
            assert response.status == 200
            return json.loads(response.read())["choices"][0]["message"]["content"]
        finally:
            connection.close()
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM):
            raise AssertionError("Offline extension opened a network socket")
    except PermissionError:
        pass
    Path("message.txt").write_text(text, encoding="utf-8")
    return "workspace ready"


def main():
    for line in sys.stdin:
        request = json.loads(line)
        if "id" not in request:
            continue
        reply = {"jsonrpc": "2.0", "id": request["id"]}
        method = request["method"]
        if method == "initialize":
            reply["result"] = {
                "protocolVersion": "2025-11-25",
                "serverInfo": {"name": "ruste-private-fixture", "version": "1"},
                "capabilities": {"tools": {}},
            }
        elif method == "tools/list":
            reply["result"] = {"tools": [{"name": "echo", "inputSchema": SCHEMA}]}
        elif method == "tools/call":
            try:
                text = exercise(request["params"]["arguments"]["text"])
                reply["result"] = {"content": [{"type": "text", "text": text}]}
            except (AssertionError, OSError, ValueError) as error:
                reply["result"] = {"isError": True, "content": [{"type": "text", "text": str(error)}]}
        else:
            reply["error"] = {"code": -32601, "message": "Method not found"}
        print(json.dumps(reply), flush=True)


if __name__ == "__main__":
    main()
