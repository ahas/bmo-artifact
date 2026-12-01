# artifact/artifact_content

Read a document's file as filed: the markdown of a record or learning book, or the HTML of a page.

## Arguments

- `documentId` (required): the document's `id`.

```
bmo use artifact/artifact_content --json '{"documentId": <id>}'
```

## Answer

- `content`: the file's bytes in base64. Decode it to read the text.
- `mediaType`: its media type, such as `text/markdown; charset=utf-8`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found`: `there is no document <id>` | Check the number with `artifact/artifact_search`. |
| `not-found`: `document <id> keeps no file` | The document has no file; read its record with `artifact/artifact_document`. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
