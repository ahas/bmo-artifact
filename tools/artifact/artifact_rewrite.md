# artifact/artifact_rewrite

Rewrite a filed document under its number. Its attachments and share links stay, and a link shows the new body.

## Arguments

- `documentId` (required): the document's `id`.
- `labels` (required): the new labels, an object of strings; they replace the old ones whole, so pass every label
  to keep. `tags` is the exception: left out it stays as it is, and `""` takes the tags off. `{}` removes every
  other label.
- `title`: the new title; default: unchanged. Not `""`.
- `body`: the new markdown, for a markdown document; default: unchanged.
- `html`: the new HTML, for a `page`; default: unchanged.

To keep the current labels, read them first with `artifact/artifact_document` and pass them back.

```
bmo use artifact/artifact_rewrite --json '{"documentId": <id>, "labels": {"category": "<word>"}, "body": "# <title>\n\n<new markdown>"}'
```

## Answer

The document as rewritten: `id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`,
`createdAt`, `changedAt`, `attachmentCount`, `hasPicture`, `permission`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `not-found`: `there is no document <id>` | Check the number with `artifact/artifact_search`. |
| `forbidden`: `this reader reads document <id> alone` | It is shared with you to read; only its owner changes it. File your own document instead. |
| `conflict`: `document <id> is a page: it takes HTML, not a body` | Pass `html` instead of `body`. |
| `conflict`: `document <id> is a record: it takes a body, not HTML` | Pass `body` instead of `html`. |
| `bad-request`: `a title, where one is given, is not empty` | Leave `title` out, or pass a real one. |
| `bad-request`: `the body is empty` | Pass the whole new body. |
| `too-large` | The call is over 96 MiB. Shorten the body. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
