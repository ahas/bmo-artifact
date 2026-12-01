# artifact/artifact_shares

List the live share links, oldest first. Every argument is optional.

## Arguments

- `documentId`: only this document's link.
- `after`: only links made after this time, in epoch milliseconds: pass the last item's `createdAt` for the next
  page.
- `limit`: how many; default: 30, at most 200.

```
bmo use artifact/artifact_shares --json '{"documentId": <id>}'
```

## Answer

- `items`: the links (`token`, `url`, `documentId`, `createdAt`, `expiresAt`).
- `more`: `true` when more remain past this page.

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
