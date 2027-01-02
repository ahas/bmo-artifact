# artifact/artifact_documents

List documents, newest first, filtered and paged. Every argument is optional.

## Arguments

- `kind`: one kind, such as `record`, `learning`, `page` or `import`.
- `scope`: one scope.
- `label`: `key:value` for documents whose label `key` is `value`, or `key` alone for those carrying it.
- `tags`: tag ids joined by commas; documents holding any of them.
- `ids`: document numbers joined by commas; those documents alone, an empty value none.
- `q`: a phrase matched whole and without regard to case in the title, the labels but `tags`, and the body.
- `picture`: `true` for only the documents that keep a picture.
- `before`: a document's `id`; only older documents.
- `after`: a document's `id`; only newer documents.
- `limit`: how many; default: 30, at most 200.

```
bmo use artifact/artifact_documents --json '{"label": "category:<word>", "limit": 50}'
```

## Answer

- `items`: the documents (`id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`,
  `createdAt`, `changedAt`, `attachmentCount`, `hasPicture`, `permission`).
- `more`: `true` when more remain past this page; call again with `before` set to the last item's `id`.

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `bad-request`: `limit is a whole number from 1` | Pass a `limit` of 1 or more. |
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
