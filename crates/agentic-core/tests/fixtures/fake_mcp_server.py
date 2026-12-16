import json
import os
import sys

TOOLS = [
    {"name": "whoami", "description": "Report pid and call count", "inputSchema": {"type": "object"}},
    {"name": "echo", "description": "Echo arguments", "inputSchema": {"type": "object"}},
    {"name": "crash", "description": "Exit the server", "inputSchema": {"type": "object"}},
    {"name": "ask_client", "description": "Send a request to the client", "inputSchema": {"type": "object"}},
]

state = {"calls": 0, "next_id": 1000, "initialized": False}


def send(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()


def read_message():
    line = sys.stdin.readline()
    if not line:
        sys.exit(0)
    return json.loads(line)


def text_result(text):
    return {"content": [{"type": "text", "text": text}]}


def ask_client(method, params):
    request_id = state["next_id"]
    state["next_id"] += 1
    send({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
    while True:
        message = read_message()
        if message.get("id") == request_id and "method" not in message:
            return message


def call_tool(params):
    name = params.get("name")
    arguments = params.get("arguments") or {}
    state["calls"] += 1
    if name == "whoami":
        return text_result(json.dumps({"pid": os.getpid(), "calls": state["calls"]}))
    if name == "echo":
        return text_result(json.dumps(arguments))
    if name == "crash":
        sys.exit(3)
    if name == "ask_client":
        reply = ask_client(arguments.get("method", "roots/list"), arguments.get("params", {}))
        return text_result(json.dumps(reply))
    return None


def handle(message):
    method = message.get("method")
    params = message.get("params") or {}
    if method == "initialize":
        return {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": "fake", "version": "1"}}
    if method == "tools/list":
        return {"tools": TOOLS}
    if method == "tools/call":
        return call_tool(params)
    if method == "resources/list":
        return {"resources": [{"name": "readme", "uri": "mem://readme"}]}
    if method == "resources/read":
        return {"contents": [{"uri": params.get("uri"), "text": "resource body"}]}
    if method == "prompts/list":
        return {"prompts": [{"name": "greet", "description": "Say hi"}]}
    if method == "prompts/get":
        return {"messages": [{"role": "user", "content": {"type": "text", "text": "hi " + json.dumps(params.get("arguments"))}}]}
    return None


def main():
    while True:
        message = read_message()
        if "id" not in message:
            state["initialized"] = state["initialized"] or message.get("method") == "notifications/initialized"
            continue
        result = handle(message)
        if result is None:
            send({"jsonrpc": "2.0", "id": message["id"], "error": {"code": -32601, "message": "unknown: " + str(message.get("params", {}).get("name") or message.get("method"))}})
        else:
            send({"jsonrpc": "2.0", "id": message["id"], "result": result})


main()
