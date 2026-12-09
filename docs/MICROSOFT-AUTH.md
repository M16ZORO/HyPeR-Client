# Microsoft account authentication setup

HyPeR Client uses Microsoft's official OAuth device-code flow. It must never ask for or store a Microsoft password.

## Required app registration

1. Open the Microsoft Entra admin center: https://entra.microsoft.com/
2. Register an application and choose **Personal Microsoft accounts** as a supported account type (or include personal Microsoft accounts if the registration also needs organizational accounts).
3. Open **Authentication** and set **Allow public client flows** to **Yes**.
4. Do **not** add a redirect URI for this device-code flow; Microsoft's device-code flow does not use one.
5. Copy the Application (client) ID from the app registration overview.
6. Configure that public client ID as `VITE_MICROSOFT_CLIENT_ID` before building the launcher.
7. Request Minecraft Services access approval for that client ID through https://aka.ms/mce-reviewappid. New third-party launcher application IDs can be rejected by Minecraft Services with HTTP 403 until Mojang approves them. This approval is separate from Microsoft Entra registration and cannot be fixed by changing OAuth scopes or redirect URIs.
8. Do not create or ship a client secret. A desktop launcher is a public client; the client ID is not a secret.

The client ID is an application identifier, not a password. Do not put a client secret in the desktop app. A desktop public client cannot safely keep a client secret.

## Multiple Microsoft accounts

The launcher must support adding more than one Microsoft account, selecting an active account, and signing out of an individual account. Each account's credentials must be stored separately using Windows-protected secure storage (for example, Windows Credential Manager or DPAPI-backed storage), never browser localStorage or logs. Account switching must not mix player UUIDs, XUIDs, entitlements, or tokens.

## Authentication sequence

The implementation must use the Microsoft `consumers` authority and request the `XboxLive.signin offline_access` scopes through the official device authorization flow. It then exchanges the Microsoft access token through Xbox Live, XSTS, and Minecraft Services. Sign-in is complete only after Minecraft Services returns a valid Java profile and the account's Java entitlement.

No password prompt, third-party token seller, offline/cracked identity, or hard-coded user token is permitted.

## Current status

The app registration/client ID is still required from the project owner. Multiple-account support is a maintainer requirement but is not yet implemented. The UI must remain clearly marked **Not connected** until a full Microsoft + Xbox + Minecraft entitlement check succeeds.

## Development attribution

This project documentation and the project-specific implementation work were developed with assistance from **ChatGPT by OpenAI**. Third-party authentication services and SDKs remain subject to their own terms and documentation.

Project maintainer contacts:
- Discord: `hyper.cs`
- Reddit: [u/ITACHI_0112](https://www.reddit.com/user/ITACHI_0112/)
See [CONTRIBUTING.md](../CONTRIBUTING.md).
