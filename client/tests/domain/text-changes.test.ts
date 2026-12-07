import { describe, expect, test } from "bun:test";

import { ARRIVED, CHANGED, changeInPlace, rememberBlocks } from "../../app/domain/text-changes";

// A text drawn again in place (docs/artifact.md, "Where a person reads it"): the blocks that did not change keep their
// elements, a block put in place of another is marked changed, one put in beside the others arrived, and a block taken
// away goes.

function drawn(html: string): HTMLElement {
  const root = document.createElement("div");

  root.innerHTML = html;
  rememberBlocks(root);

  return root;
}

describe("a text changed in place", () => {
  test("keeps the blocks that did not change, marks the one replaced changed and the one put in arrived", () => {
    const root = drawn("<p>One.</p><p>Two.</p><p>Three.</p>");
    const [one, two, three] = [...root.children];

    // What was drawn into a block after it stood never makes it a different block.
    one!.setAttribute("data-coloured", "light");

    const changed = changeInPlace(root, "<p>One.</p><p>Two, changed.</p><p>Three.</p><p>Four.</p>")!;
    const blocks = [...root.children];

    expect(blocks.map((block) => block.textContent)).toEqual(["One.", "Two, changed.", "Three.", "Four."]);
    expect(blocks[0]).toBe(one!);
    expect(blocks[2]).toBe(three!);
    expect(blocks).not.toContain(two!);
    expect(blocks[1]!.hasAttribute(CHANGED)).toBe(true);
    expect(blocks[3]!.hasAttribute(ARRIVED)).toBe(true);
    expect(blocks[0]!.hasAttribute(CHANGED) || blocks[0]!.hasAttribute(ARRIVED)).toBe(false);
    expect(changed.added).toEqual([blocks[1] as HTMLElement, blocks[3] as HTMLElement]);
    expect(changed.removed).toEqual([two as HTMLElement]);
  });

  test("puts a new block in between two that stay, and takes one away, the marks of the change before let go", () => {
    const root = drawn("<p>One.</p><p>Two.</p><p>Three.</p>");

    changeInPlace(root, "<p>One.</p><figure><img src=\"a.png\" alt=\"A\"></figure><p>Two.</p><p>Three.</p>");

    const arrived = root.children[1]!;

    expect(arrived.hasAttribute(ARRIVED)).toBe(true);

    changeInPlace(root, "<p>One.</p><figure><img src=\"a.png\" alt=\"A\"></figure><p>Three.</p>");

    expect([...root.children].map((block) => block.tagName)).toEqual(["P", "FIGURE", "P"]);
    expect(root.children[1]).toBe(arrived);
    expect(arrived.hasAttribute(ARRIVED)).toBe(false);
    expect(root.textContent).toBe("One.Three.");
  });

  test("changes nothing and answers null where the new text holds words outside any block", () => {
    const root = drawn("<p>One.</p>");
    const before = root.innerHTML;

    expect(changeInPlace(root, "loose words<p>One.</p>")).toBeNull();
    expect(root.innerHTML).toBe(before);
  });

  test("answers null for a text whose blocks were never remembered", () => {
    const root = document.createElement("div");

    root.innerHTML = "<p>One.</p>";

    expect(changeInPlace(root, "<p>Two.</p>")).toBeNull();
    expect(root.textContent).toBe("One.");
  });
});
