# artifact/artifact_attach

Attach one file to a document. File or rewrite the body first so that it draws every picture by the name you
attach it under: `![a caption](<name>)`.

## Arguments

- `documentId` (required): the document's `id`.
- `name` (required): the file's name, as the body draws it, such as `chart.png`. Must be new on the document.
- `mediaType` (required): its media type, such as `image/png` or `audio/ogg`. Used when the bytes do not tell.
- `content` (required): the file's bytes in base64. At most 64 MiB.
- `role`: `head` shows the file at the document's head, such as a narration's sound in its listen band; default:
  none. Name a narration's sounds by language last (`narration-ko.ogg`, `narration-en.ogg`); one marked `head`
  brings the others beside it.

```
bmo use artifact/artifact_attach --json '{"documentId": <id>, "name": "chart.png", "mediaType": "image/png", "content": "<base64>"}'
```

## Answer

The attachment: `id`, `documentId`, `name`, `mediaType`, `kind`, `role`, `byteCount`, `createdAt`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `bad-request`: `the body draws no picture named <name> ...` | Nothing was attached. Rewrite the body with `artifact/artifact_rewrite` to draw `![caption](<name>)`, then attach again. |
| `bad-request`: `document <id> already keeps a file named <name>` | Put the changed file in its place with `artifact/artifact_replace_attachment`, naming the attachment's `id`. |
| `bad-request`: `an attachment needs a name` | Pass `name`. |
| `not-found` | Check `documentId` with `artifact/artifact_search`. |
| `too-large` | The file is over 64 MiB. Make it smaller. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
