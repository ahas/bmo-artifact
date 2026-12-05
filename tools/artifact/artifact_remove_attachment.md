# artifact/artifact_remove_attachment

Remove a file a document keeps, for good: its row and its bytes go. A picture the body still draws by its name
then draws nothing, so rewrite the body first with `artifact/artifact_rewrite`. To change a file, replace it
with `artifact/artifact_replace_attachment` instead.

## Arguments

- `documentId` (required): the document's `id`.
- `attachmentId` (required): the attachment's `id`, as `artifact/artifact_attachments` lists it.

```
bmo use artifact/artifact_remove_attachment --json '{"documentId": <id>, "attachmentId": <id>}'
```

## Answer

Nothing: `{}`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found` | The document keeps no such attachment. Check both numbers. |
| `forbidden` | This session reads the document alone; only its owner changes it. Report it; do not retry. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
