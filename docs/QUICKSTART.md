---
title: "Quickstart - rgotify"
created: "2026-07-30"
updated: "2027-01-02"
---

# Quickstart

Let Claude send you push notifications through your Gotify server. It takes about
5 minutes.

## What you need

- A running [Gotify](https://gotify.net/) server.
- [Node.js](https://nodejs.org/), which brings the `npx` command. Without it, see
  [the other ways to install rgotify](../README.md#install-it).

## 1. Get your tokens from Gotify

You create 2 tokens in the Gotify web page.

**App token**, for sending notifications:

1. Open **Apps** and choose **Create Application**.
2. Give it a name, such as `claude-notifications`.
3. Copy the token. It starts with `A`.

**Client token**, for everything else:

1. Open **Clients** and create one, for example `claude`.
2. Copy the token. It starts with `C`.

## 2. Tell rgotify about them

```bash
export GOTIFY_URL=https://gotify.example.com
export GOTIFY_CLIENT_TOKEN=Cxxxxxxxxxxxxxxxx
export GOTIFY_APP_TOKEN=Axxxxxxxxxxxxxxxx
```

## 3. Check that it works

```bash
npx -y @dinglebear/rgotify health
npx -y @dinglebear/rgotify send "Hello from rgotify" --title "Test"
```

The notification should show up in Gotify. If it doesn't, run
`npx -y @dinglebear/rgotify doctor`, which says what to fix.

## 4. Connect Claude Code

```bash
claude mcp add gotify \
  -e GOTIFY_URL="$GOTIFY_URL" \
  -e GOTIFY_CLIENT_TOKEN="$GOTIFY_CLIENT_TOKEN" \
  -e GOTIFY_APP_TOKEN="$GOTIFY_APP_TOKEN" \
  -- npx -y @dinglebear/rgotify mcp
```

Start Claude Code again and ask: "Send a Gotify notification that says the
deployment is done."

## Share one server over the network

Do this if several apps or computers should use the same rgotify.

1. Make a password for it. Keep it with your other secrets:

   ```bash
   export GOTIFY_MCP_TOKEN=$(openssl rand -hex 32)
   ```

2. Start the server. It listens on port 40020, on every network of this computer:

   ```bash
   npx -y @dinglebear/rgotify serve
   ```

3. In another terminal, check that it answers:

   ```bash
   curl -sf http://localhost:40020/health
   # {"status":"ok"}
   ```

4. Connect Claude Code to it. Use the same `GOTIFY_MCP_TOKEN` here:

   ```bash
   claude mcp add --transport http gotify http://localhost:40020/mcp \
     --header "Authorization: Bearer $GOTIFY_MCP_TOKEN"
   ```

To send a real notification without an AI app:

```bash
curl -s -X POST http://localhost:40020/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -H "Authorization: Bearer $GOTIFY_MCP_TOKEN" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "gotify_send",
      "arguments": {
        "message": "Hello from rgotify!",
        "title": "Test"
      }
    }
  }'
```

Before you use it from other computers, read
[Who can use it](../README.md#who-can-use-it). To run it in a container, see
[Run it with Docker](../README.md#run-it-with-docker).

## Next

- [README](../README.md): every tool, command and setting explained.
- [Full list](INVENTORY.md): every action, input and setting.
- [How it is built](stack/ARCH.md).
