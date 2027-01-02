# Security policy

Found a security problem? Please report it in private: open the **Security** tab of
`dinglebear-ai/rgotify` on GitHub and choose **Report a vulnerability**.

These matter most:

- someone can get hold of Gotify tokens, OAuth keys or the server's password;
- someone can use the MCP server without the password, sign-in or permission it asks for;
- something can be deleted in Gotify without the confirmation;
- input to a tool or command can change the command, address, header or request that is sent;
- a tool or command gets around the checks in `GotifyService`;
- a release, the installer, the npm package, a plugin or the registry entry can contain files that nobody checked.

Don't open a public issue that contains real passwords or tokens, or a working way to
steal them, get past a check or publish a changed file.
