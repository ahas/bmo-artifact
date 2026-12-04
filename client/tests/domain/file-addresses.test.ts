import { afterEach, expect, test } from "bun:test";

import { attachmentAddress, pictureAddress } from "../../app/domain/artifact";
import { sharedAttachmentAddress, sharedPictureAddress } from "../../app/domain/shared-document";

// A kept file and a cover asked for at an address naming their time of change (`docs/api.md`, "Attachments"), so
// a file replaced under its own number is never shown from a reader's cache.

const NUXT = ["useAppConfig", "useRuntimeConfig"] as const;

function relayed(): void {
  Object.assign(globalThis, {
    useAppConfig: () => ({ bmoUi: { relayBase: "/relay" } }),
    useRuntimeConfig: () => ({ app: { baseURL: "/" } })
  });
}

afterEach(() => {
  for (const name of NUXT) Reflect.deleteProperty(globalThis, name);
});

test("a kept file's address names its time of change, before the word to save it", () => {
  relayed();

  const file = { id: 7, changedAt: 1700000000123 };

  expect(attachmentAddress(3, file)).toEndWith("/documents/3/attachments/7?version=1700000000123");
  expect(attachmentAddress(3, file, true)).toEndWith("/documents/3/attachments/7?version=1700000000123&download=true");
  expect(sharedAttachmentAddress("a b", file, true)).toEndWith("/shares/a%20b/attachments/7?version=1700000000123&download=true");
});

test("a new time of change is a new address for the same file", () => {
  relayed();

  expect(attachmentAddress(3, { id: 7, changedAt: 1 })).not.toBe(attachmentAddress(3, { id: 7, changedAt: 2 }));
});

test("a cover's address names its document's time of change", () => {
  relayed();

  const document = { id: 3, changedAt: 1700000000999 };

  expect(pictureAddress(document)).toEndWith("/documents/3/picture?version=1700000000999");
  expect(sharedPictureAddress("tok", document)).toEndWith("/shares/tok/picture?version=1700000000999");
});
