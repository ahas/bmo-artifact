# artifact/artifact_document

Read one document's record, without its file.

## Arguments

- `documentId` (required): the document's `id`.

```
bmo use artifact/artifact_document --json '{"documentId": <id>}'
```

## Answer

`id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`, `createdAt`, `changedAt` (epoch
milliseconds), `attachmentCount`, `hasPicture`, and `permission`, present as `read` only when the document is shared with you
to read. Read the file itself with `artifact/artifact_content`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found`: `there is no document <id>` | Check the number with `artifact/artifact_search`. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
