// The organisation screen's storage tab (docs/api.md, "Storage places"): a link's storage setting read and written,
// and the words each kind of place and setting is shown by. A kind or a setting the pack has no word for is shown by
// its own name, so a kind the service adds is offered before its word is written.

import { artifactAddress } from "./artifact";

import type { Translate } from "bmo-ui/shared/wording";
import type { ArtifactStorageView } from "../../shared/types";

/** The choice of following the link above in the storage form. */
export const FOLLOWS = "inherit";

export type StorageValue = { place: string } & Record<string, unknown>;

const PLACE_WORDS: Readonly<Record<string, string>> = {
  local: "artifact.storage.place_local",
  sharepoint: "artifact.storage.place_sharepoint"
};

const FIELD_WORDS: Readonly<Record<string, string>> = {
  "sharepoint.site": "artifact.storage.sharepoint_site",
  "sharepoint.drive": "artifact.storage.sharepoint_drive",
  "sharepoint.folder": "artifact.storage.sharepoint_folder",
  "sharepoint.account": "artifact.storage.sharepoint_account"
};

const UNSET_WORDS: Readonly<Record<string, string>> = {
  "sharepoint.account": "artifact.storage.sharepoint_account_unset"
};

// Opaque ids no reader checks on the page, which only the form shows.
const FORM_ALONE: ReadonlySet<string> = new Set(["sharepoint.site", "sharepoint.drive"]);

const ERROR_WORDS: Readonly<Record<string, string>> = {
  locked: "artifact.storage.error_locked",
  forbidden: "artifact.storage.error_forbidden",
  "no-such-kind": "artifact.storage.error_unavailable",
  "bad-request": "artifact.storage.error_bad_value",
  "bad-value": "artifact.storage.error_bad_value",
  "upstream-failed": "artifact.storage.error_unavailable"
};

/** A kind of place's word, the local place's where none is named. */
export function placeName(t: Translate, place: string | null): string {
  const name = place ?? "local";
  const key = PLACE_WORDS[name];

  return key === undefined ? name : t(key);
}

export function inFormAlone(place: string, field: string): boolean {
  return FORM_ALONE.has(`${place}.${field}`);
}

/** A setting's label. */
export function fieldLabel(t: Translate, place: string, field: string): string {
  const key = FIELD_WORDS[`${place}.${field}`];

  return key === undefined ? field : t(key);
}

/** What an optional setting left unset comes to. */
export function unsetLine(t: Translate, place: string, field: string): string {
  return t(UNSET_WORDS[`${place}.${field}`] ?? "artifact.storage.unset");
}

/** A refused call in the screen's own words. */
export function storageFailure(t: Translate, error: unknown): string {
  const code = (error as { data?: { code?: unknown } } | null)?.data?.code;

  return t((typeof code === "string" ? ERROR_WORDS[code] : undefined) ?? "artifact.storage.error_failed");
}

const route = (link: string): string => artifactAddress(`/storage/${encodeURIComponent(link)}`);

export function readStorage(link: string): Promise<ArtifactStorageView> {
  return $fetch<ArtifactStorageView>(route(link));
}

export async function writeStorage(link: string, value: StorageValue | null): Promise<void> {
  await $fetch(route(link), { method: "PUT", body: { value } });
}

export async function writeStorageDelegation(link: string, delegation: string): Promise<void> {
  await $fetch(`${route(link)}/delegation`, { method: "PUT", body: { delegation } });
}
