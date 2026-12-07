// A text drawn again in place (docs/artifact.md, 「Where a person reads it」): the blocks of the new HTML are matched
// against the blocks standing, each by the HTML it was drawn from, so a block whose HTML is the same keeps its
// element and all that was drawn into it, a block that went folds away where it stood, and a block that came is put in where it
// stands. A block that came in place of one that went is marked changed, one that came beside the others arrived,
// and the screen's style lights each up once.

import { diffArrays } from "diff";

/** The mark a block put in place of one that went carries until the text changes again. */
export const CHANGED = "data-text-changed";

/** The mark a block that came beside the others carries until the text changes again. */
export const ARRIVED = "data-text-arrived";

/** The mark a block that went carries while it folds away, after which it is taken out. */
export const LEAVING = "data-text-leaving";

// A block that went folds its height to nothing where it stood, the blocks around it closing up, and is taken out
// once its folding ends; where nothing folds it, as for a reader who asked for less motion, it is taken out at once.
function leave(block: HTMLElement): void {
  block.setAttribute(LEAVING, "");
  block.setAttribute("aria-hidden", "true");

  const folding = typeof block.getAnimations === "function" ? block.getAnimations() : [];

  if (folding.length === 0) {
    block.remove();
    return;
  }

  void Promise.all(folding.map((animation) => animation.finished)).then(
    () => block.remove(),
    () => block.remove()
  );
}

// The HTML each block standing was drawn from, before anything was drawn into it.
const drawnFrom = new WeakMap<Element, string>();

/** Each block standing in `root` remembered by the HTML it was drawn from: call it before anything is drawn into them. */
export function rememberBlocks(root: HTMLElement): void {
  for (const block of root.children) drawnFrom.set(block, block.outerHTML);
}

/** What changing a text in place came to: the blocks put in, and those taken away. */
export interface InPlace {
  added: HTMLElement[];
  removed: HTMLElement[];
}

// The blocks of an HTML text as the browser reads it, or null where it holds words outside any block, which only a
// whole drawing places right.
function blocksOf(html: string): HTMLElement[] | null {
  const template = document.createElement("template");

  template.innerHTML = html;

  const loose = [...template.content.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim() !== "");

  return loose ? null : [...template.content.children].filter((block): block is HTMLElement => block instanceof HTMLElement);
}

/**
 * `root`'s text changed to `html` in place, block by block, or null where it cannot be: a block standing that was
 * never remembered, or words in `html` outside any block. Nothing is changed where it answers null.
 */
export function changeInPlace(root: HTMLElement, html: string): InPlace | null {
  // A block still folding away from the change before is done with: it is taken out now.
  for (const block of [...root.querySelectorAll(`:scope > [${LEAVING}]`)]) block.remove();

  const standing = [...root.children].filter((block): block is HTMLElement => block instanceof HTMLElement);
  const before = standing.map((block) => drawnFrom.get(block));
  const coming = blocksOf(html);

  if (coming === null || before.some((source) => source === undefined)) return null;

  const after = coming.map((block) => block.outerHTML);
  const placed: HTMLElement[] = [];
  const added: HTMLElement[] = [];
  const removed: HTMLElement[] = [];
  const parts = diffArrays(before as string[], after);
  let old = 0;
  let next = 0;

  for (const [index, part] of parts.entries()) {
    if (part.removed) {
      removed.push(...standing.slice(old, old + part.count));
      old += part.count;
    } else if (part.added) {
      // A run that came beside a run that went took its place.
      const replacing = parts[index - 1]?.removed === true || parts[index + 1]?.removed === true;

      for (const block of coming.slice(next, next + part.count)) {
        drawnFrom.set(block, block.outerHTML);
        block.setAttribute(replacing ? CHANGED : ARRIVED, "");
        placed.push(block);
        added.push(block);
      }

      next += part.count;
    } else {
      placed.push(...standing.slice(old, old + part.count));
      old += part.count;
      next += part.count;
    }
  }

  for (const block of standing) {
    block.removeAttribute(CHANGED);
    block.removeAttribute(ARRIVED);
  }

  // Each block placed after the one before it, the blocks that went left standing where they stood while they fold.
  let previous: Element | null = null;

  for (const block of placed) {
    let at: Element | null = previous === null ? root.firstElementChild : previous.nextElementSibling;

    while (at !== null && removed.includes(at as HTMLElement) && at !== block) at = at.nextElementSibling;

    if (at !== block) root.insertBefore(block, at);

    previous = block;
  }

  for (const block of removed) leave(block);

  return { added, removed };
}
