# Microsoft account authentication setup

HyPeR Client uses Microsoft's official OAuth device-code flow. It must never ask for or store a Microsoft password.

## Required app registration

1. Open the Microsoft Entra admin center: https://entra.microsoft.com/
2. Register a public-client application for the launcher.
3. Enable **Allow public client flows**.
4. Add the device-code/public-client redirect support required by Microsoft's device authorization flow.
5. Copy the Application (client) ID.
6. Configure that ID as the launcher's public OAuth client ID before enabling sign-in.

The client ID is an application identifier, not a password. Do not put a client secret in the desktop app. A desktop public client cannot safely keep a client secret.

## Authentication sequence

The implementation must use the official Microsoft identity platform device authorization endpoint, then exchange the Microsoft access token through Xbox Live, XSTS, and Minecraft Services. Sign-in is complete only after Minecraft Services returns a valid Java profile and entitlement.

No password prompt, third-party token seller, offline/cracked identity, or hard-coded user token is permitted.

## Current status

The app registration/client ID is still required from the project owner. The UI must remain clearly marked **Not connected** until a full Microsoft + Xbox + Minecraft entitlement check succeeds.

## Development attribution

This project documentation and the project-specific implementation work were developed with assistance from **ChatGPT by OpenAI**. Third-party authentication services and SDKs remain subject to their own terms and documentation.

Project maintainer contacts:
- Discord: `hyper.cs`
- Reddit: [u/ITACHI_0112](https://www.reddit.com/user/ITACHI_0112/)
See [CONTRIBUTING.md](../CONTRIBUTING.md).
