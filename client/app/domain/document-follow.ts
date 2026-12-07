// One document followed while it is read (docs/api.md, 「Events」): the service's stream of that document's changes,
// through the console's relay, so the screen reads it again whenever it changes and the reader never presses to see
// the newest. The browser resumes the stream after the last change it heard; where the service ends it or refuses to
// resume, the screen reads the document afresh and follows it again, and gives up once the document can no longer
// be read.

import { artifactAddress } from "./artifact";

/** One change the stream tells of, by its kind: `document.changed`, `document.deleted`, `attachment.created`, … */
export type FollowedChange = { kind: string };

/** The kinds a document's stream tells of. */
export const FOLLOWED_KINDS = [
  "document.created",
  "document.changed",
  "document.deleted",
  "attachment.created",
  "attachment.replaced",
  "attachment.deleted"
] as const;

// How long a stream that ended waits before it is opened afresh.
const REOPEN_MS = 3_000;

/** What the screen hands its follower: what to do on a change, and how to read the document afresh. */
export interface Follower {
  /** A change was told of. */
  changed: (change: FollowedChange) => void;
  /** The stream is opened afresh after it ended: read the document again; false where it can no longer be read. */
  reread: () => Promise<boolean>;
}

/** The document `id` names followed until `stop` is called. */
export function followDocument(id: number, follower: Follower): { stop: () => void } {
  let source: EventSource | null = null;
  let reopening: ReturnType<typeof setTimeout> | null = null;
  let standing = true;

  function read(message: MessageEvent<string>): void {
    follower.changed({ kind: message.type });
  }

  function open(): void {
    source = new EventSource(artifactAddress(`/documents/${id}/events`));

    for (const kind of FOLLOWED_KINDS) source.addEventListener(kind, read);

    source.onerror = () => {
      // The browser reconnects on its own while the stream stands open; once it gives up the screen opens it afresh.
      if (source?.readyState !== EventSource.CLOSED || !standing) return;

      source = null;
      reopening = setTimeout(async () => {
        reopening = null;

        if (standing && (await follower.reread()) && standing) open();
      }, REOPEN_MS);
    };
  }

  open();

  return {
    stop(): void {
      standing = false;

      if (reopening !== null) clearTimeout(reopening);

      reopening = null;
      source?.close();
      source = null;
    }
  };
}
