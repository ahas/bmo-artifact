# artifact/artifact_attachments

List the files a document keeps, in the order they were kept: each one's `id` is what
`artifact/artifact_replace_attachment` and `artifact/artifact_remove_attachment` take.

## Arguments

- `documentId` (required): the document's `id`.
- `after`: only the attachments after this `id`, for the next page; default: from the first.
- `limit`: at most this many, 1 to 200; default: 30.

```
bmo use artifact/artifact_attachments --json '{"documentId": <id>}'
```

## Answer

`items`, each an attachment (`id`, `documentId`, `name`, `mediaType`, `kind`, `role`, `byteCount`, `createdAt`),
and `more`, true where more stand past the page: ask again with `after` set to the last `id`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found` | Check `documentId` with `artifact/artifact_search`. |
| `bad-request`: `limit is a whole number from 1` | Pass a `limit` from 1 to 200, or none. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
