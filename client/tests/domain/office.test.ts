import { describe, expect, test } from "bun:test";

import { engineMessage, hostReady, officeMode, officePath } from "../../app/domain/office";

// How a document's office files open in the office engine (`docs/artifact.md`, "Office files"): which open by their
// extension, the screen's path for one, and the one message of the engine's page the screen acts on.

const OFFERED = { edit: ["docx", "xlsx"], view: ["doc"] };

describe("an office file", () => {
  test("opens by its extension in any case, changed in place or shown alone as the engine offers", () => {
    expect(officeMode(OFFERED, "Plan.DOCX")).toBe("edit");
    expect(officeMode(OFFERED, "old.doc")).toBe("view");
    expect(officeMode(OFFERED, "notes.txt")).toBeNull();
    expect(officeMode(OFFERED, "docx")).toBeNull();
    expect(officeMode({ edit: [], view: [] }, "Plan.docx")).toBeNull();
  });

  test("opens on its own screen under the document's number", () => {
    expect(officePath(42, { id: 7 })).toBe("/artifact/files/42/7");
  });

  test("is shown once the engine's page says its frame stands, and that page is told the screen hears it", () => {
    const ready = { MessageId: "App_LoadingStatus", Values: { Status: "Frame_Ready" } };

    expect(engineMessage(JSON.stringify(ready))).toBe("frame-ready");
    expect(engineMessage(ready)).toBe("frame-ready");
    expect(engineMessage(JSON.stringify({ MessageId: "App_LoadingStatus", Values: { Status: "Document_Loaded" } }))).toBeNull();
    expect(engineMessage("not json")).toBeNull();
    expect(engineMessage(null)).toBeNull();
    expect(JSON.parse(hostReady())).toEqual({ MessageId: "Host_PostmessageReady" });
  });
});
