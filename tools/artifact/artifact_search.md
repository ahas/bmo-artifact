# artifact/artifact_search

Find documents by a phrase in their title, labels or body, newest first. Search before filing a topic: a topic
already filed is rewritten with `artifact/artifact_rewrite`, not filed again.

## Arguments

- `q` (required): the phrase, matched whole and without regard to case.
- `kind`: one kind, such as `record`; default: all kinds.
- `scope`: one scope; default: all scopes.

```
bmo use artifact/artifact_search --json '{"q": "<topic>"}'
```

## Answer

- `items`: the documents (`id`, `kind`, `title`, `description`, `labels`, `scope`, `actorName`, `owner`, `ownerUnit`,
  `createdAt`, `changedAt`, `attachmentCount`, `hasPicture`, `permission`), at most 30.
- `more`: `true` when more match; page through them with `artifact/artifact_documents` (`q`, `before`).

## Refusals

An answer with `isError: true` is a refusal; its text says why.

| Refusal | What to do |
|---|---|
| `the session acts for no account and no unit` | Stop: this session cannot reach documents. Report it; do not retry. |
| Text starting `ERROR:` | The tool's deployment is broken. Report the text; do not retry. |
| `bad-request`: `the arguments are not the shape this tool takes` | Fix the argument the text names and call again. |
| `unauthorized` | The deployment's token is wrong. Report it; do not retry. |
| `upstream-failed` or `failed` | Call once more; if it fails again, report the text. |
| `error` with no `code` | The service did not answer. Call once more; if it fails again, report it. |
