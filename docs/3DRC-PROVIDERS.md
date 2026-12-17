# Summary provider connections

Open Settings, choose Summary settings, then use **Provider connections**.
Select a provider, finish its setup, and choose **Use [provider]** to save and
activate it immediately. Existing providers remain in the advanced model picker.

## TAMU Gateway

The default base URL is `https://gateway.api.tamu.ai/v1`. Enter your own gateway
API key. The **Model** dropdown loads available models from that connection.
Choose a model and use **Refresh models** to update the list. An existing gateway
configuration is offered automatically. **Test connection** sends a small synthetic request.

## TAMU AI Chat

Use **Open TAMU sign-in** to sign in at `https://chat.tamu.ai`, then follow
**API key instructions** to create your own API key. Paste it once, choose a model
from the dropdown, test, and activate the connection. IDs are case-sensitive:
for example, `protected.gpt-4.1` has a period after `protected`, not a hyphen.
The preset base URL is `https://chat-api.tamu.ai/openai`; do not append `/v1`.
Your institution's API documentation takes precedence if its endpoint changes.
Meetily explicitly requests non-streamed JSON completions. AI Chat otherwise
defaults to server-sent events, which a JSON-only client cannot parse.

TAMU AI Chat and TAMU Gateway retain separate keys and models. Browser sign-in
alone does not authenticate the native app's API requests. Institutional access
requirements vary; an HTML access/login page is reported as a connection error,
never treated as a model response. The app does not extract browser cookies or
automate institutional authentication. Live AI Chat requests require your key
and institution's API access and have not been validated with a team account.

## OpenAI Codex

The Windows installer includes the official, unmodified Codex CLI 0.177.4.
Choose **Sign in with ChatGPT** and complete the browser flow yourself. Successful
sign-in activates Codex for summaries. For an existing session, choose **Use
OpenAI Codex**. **Refresh status** checks authentication; **Test Codex connection**
verifies a complete synthetic backend response using the selected model. **Sign
out** ends Meetily's Codex session. The model dropdown loads your account's
available models through the official CLI; **Account default** follows its default.
Codex usage follows your account's access,
workspace policy, and usage allowance; switching does not grant additional quota.

Meetily uses a separate Codex home and the Windows credential store, without
reading or copying an existing Codex login. It runs ephemeral summary requests
in an empty temporary workspace, sends the prompt through standard input, and
disables shell execution, plugins, connectors, browser/computer tools, and web
search. User coding configuration and execution rules are not loaded. Incomplete
or failed responses are not saved as successful summaries. Canceling a summary
terminates its child process. No transcripts are put in command-line arguments.

Browser sign-in requires the user's interaction. After the user signed in,
authenticated Codex model discovery and a synthetic text response were verified
on Windows. TAMU Gateway model discovery and TAMU AI Chat model discovery and a
synthetic response were also verified using the user's saved connections. This
does not establish access for other accounts. No credentials or meeting data
are included in these examples or in the installer.

Official documentation: [Codex authentication](https://developers.openai.com/codex/auth)
and [noninteractive mode](https://developers.openai.com/codex/noninteractive).
The account model dropdown uses the official [model/list protocol](https://developers.openai.com/codex/app-server#models).

## Scientific image analysis

Image analysis has its own approved endpoint and vision model in General
settings. It interprets screenshot pixels and nearby transcript segments before
the selected summary model writes the report. Changing summary providers does
not silently authorize a new destination for images. Review and save image
settings when changing that endpoint. Text-only meetings do not need a vision
gateway. The selected summary model is preserved rather than replaced with the
vision model.

Saved TAMU preset keys and newly saved custom-server keys are protected with
Windows DPAPI for the current Windows account. Legacy plaintext settings remain
readable and are encrypted on the next save; other legacy provider key columns
and old backups are not automatically migrated. Treat the entire app profile
and its backups as private. Use a provider/account authorized for the material
you submit. The repository and installer contain no shared account or key.
Older builds cannot use the newly encrypted custom-server key format; re-enter
credentials if returning to an older version or moving to another Windows account.
