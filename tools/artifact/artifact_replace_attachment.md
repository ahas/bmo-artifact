# artifact/artifact_replace_attachment

Put new bytes in place of a file a document keeps. The attachment keeps its `id` and its `name`, so the body
that draws it by name, its share links and a head sound's listen band all serve the new file at once. Use it for
a changed picture, or a narration spoken anew after the document was rewritten. Find the attachment's `id` with
`artifact/artifact_attachments`.

## Arguments

- `documentId` (required): the document's `id`.
- `attachmentId` (required): the attachment's `id`.
- `content` (required): the new bytes in base64. At most 64 MiB.
- `mediaType`: their media type, such as `image/png` or `audio/ogg`. Used when the bytes do not tell.
- `role`: a new role, such as `head`; default: the role the file had.

```
bmo use artifact/artifact_replace_attachment --json '{"documentId": <id>, "attachmentId": <id>, "mediaType": "audio/ogg", "content": "<base64>"}'
```

## Answer

The attachment: `id`, `documentId`, `name`, `mediaType`, `kind`, `role`, `byteCount`, `createdAt`, the last now
the moment the new bytes were kept.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found` | The document keeps no such attachment. Check both numbers. |
| `forbidden` | This session reads the document alone; only its owner changes it. Report it; do not retry. |
| `conflict`: `attachment <id> is open in the office engine` | Someone has the file open. Make the change with `artifact/artifact_office_edit`, so their window shows it. |
| `too-large` | The file is over 64 MiB. Make it smaller. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `bad-request`: `content is not base64` | Send the bytes in standard base64. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
