import { artifactAddress } from "./artifact";

import type { ArtifactAttachment, ArtifactOfficeFormats, ArtifactOfficeSession } from "../../shared/types";

// Office files a document keeps, opened in the office engine the service stands beside (`docs/artifact.md`,
// "Office files"): which extensions it edits and which it only shows, and the session one file is opened with.

/** How an office file opens for a reader who reaches the document whole: changed in place, or shown alone. */
export type OfficeMode = "edit" | "view";

let formats: Promise<ArtifactOfficeFormats> | null = null;

/** The extensions the engine edits and shows, read once; none where no engine stands or the call fails. */
export function readOfficeFormats(): Promise<ArtifactOfficeFormats> {
  formats ??= $fetch<ArtifactOfficeFormats>(artifactAddress("/office/formats")).catch(() => {
    formats = null;

    return { edit: [], view: [] };
  });

  return formats;
}

/** How a file of this name opens in the engine, none where its extension is not one the engine reads. */
export function officeMode(offered: ArtifactOfficeFormats, name: string): OfficeMode | null {
  const dot = name.lastIndexOf(".");
  const extension = dot < 0 ? "" : name.slice(dot + 1).toLowerCase();

  if (extension === "") return null;
  if (offered.edit.includes(extension)) return "edit";
  if (offered.view.includes(extension)) return "view";

  return null;
}

/** The screen's path one office file of a document opens at. */
export function officePath(documentId: number, attachment: Pick<ArtifactAttachment, "id">): string {
  return `/artifact/files/${documentId}/${attachment.id}`;
}

/** A session opening one file to the engine for this reader, the engine's words in `language`. */
export function openOffice(documentId: number, attachmentId: number, language: string): Promise<ArtifactOfficeSession> {
  return $fetch<ArtifactOfficeSession>(artifactAddress(`/documents/${documentId}/attachments/${attachmentId}/office`), {
    method: "POST",
    body: { language }
  });
}

/** What a message from the engine's page says that the screen acts on: that its frame stands. */
export type EngineMessage = "frame-ready";

/** What an engine's message says, read from the JSON the engine posts; none for any other message. */
export function engineMessage(data: unknown): EngineMessage | null {
  let read: unknown = data;

  if (typeof data === "string") {
    try {
      read = JSON.parse(data);
    } catch {
      return null;
    }
  }

  if (typeof read !== "object" || read === null) return null;

  const { MessageId, Values } = read as { MessageId?: unknown; Values?: { Status?: unknown } };

  return MessageId === "App_LoadingStatus" && Values?.Status === "Frame_Ready" ? "frame-ready" : null;
}

/** The message telling the engine's page the screen hears it, which it waits on before it sends the rest. */
export function hostReady(): string {
  return JSON.stringify({ MessageId: "Host_PostmessageReady" });
}
