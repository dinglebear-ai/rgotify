# Product

<!-- impeccable:product-schema 1 -->
<!-- Written from the README, the code and the Aurora design system, without an interview. The principles are inferred. Correct what is wrong. -->

## Platform

web

## Users

People who run Gotify and use an AI app such as Claude or Codex. Many have never set up an MCP server.

They come to:

- Get a notification from an assistant when something is done.
- Read and sort their messages by asking.
- Add or remove Gotify apps and clients.

## Product Purpose

rgotify lets an AI app send Gotify notifications and look after messages, apps and clients. It works when a message from an assistant arrives like any other.

## Positioning

It covers reading and managing in Gotify, and not only sending.

## Operating Context

- People meet it in 4 places: the README on GitHub and npm, the list of tools in their AI app, the answers in the chat, and the `rgotify` command.
- Most of its words are read inside another app, in a chat, beside tools of other servers. They have to make sense there on their own.
- With sign-in through Google turned on, people also see a few small sign-in pages. They come from Labby's shared sign-in library, so their look is changed there and not here.

## Capabilities and Constraints

- It needs a Gotify server that already runs. rgotify does not replace it, and keeps no copy of the messages.
- It can delete messages, apps and clients. An agent has to say that it means to delete, unless the owner turned that off.
- Words: message, notification, app, client, token, tool. "App" and "client" mean what they mean in Gotify, so say "AI app" for Claude or Codex.

## Brand Commitments

- The name is rgotify, in small letters. Gotify is the separate project that it works with.
- The logo shows a message with a new-message dot. Its colors are the same in every theme.
- The look and the wording follow Aurora, the design system of all Dinglebear projects.
- Plain English that someone who never ran a server understands. Whole sentences and sentence case. No emoji.

## Evidence on Hand

- `README.md` has real commands and settings, and `assets/` has the logo and the icons.
- There are no testimonials, user counts or benchmarks. Don't invent any.

## Product Principles

1. Say first what it does for the reader, then how to install it, then the details.
2. Say clearly what can be changed or lost before it happens.
3. A failure says what happened and what to do next.
4. Call things what Gotify calls them, so that people find them again there.

## Accessibility & Inclusion

- Plain English, short sentences, and one idea in each. A technical name gets a short explanation the first time.
- Every picture in the README has a text that says what it shows.
- Color or an icon never says something alone: there is always a word too.
