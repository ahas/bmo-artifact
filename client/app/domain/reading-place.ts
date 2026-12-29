import { onBeforeUnmount, onMounted } from "vue";

import type { Ref } from "vue";

// The reader's place in a scrolling box, held over a change of its width (docs/artifact.md, 「Where a person reads
// it」): the lines wrap anew, so the element at the box's top is put back where it stood rather than the same offset.

// The element at the box's top: how much of its height stands above the line, or how far under the line it starts.
type Place = { element: Element; above: number } | { element: Element; below: number };

function placeIn(box: HTMLElement): Place | null {
  const line = box.getBoundingClientRect().top;
  let element: Element = box;

  for (;;) {
    const child = Array.from(element.children).find((one) => {
      const rect = one.getBoundingClientRect();

      return rect.height > 0 && rect.bottom > line;
    });

    if (child === undefined) break;

    element = child;
    if (child.getBoundingClientRect().top >= line) break;
  }

  if (element === box) return null;

  const rect = element.getBoundingClientRect();

  return rect.top < line ? { element, above: (line - rect.top) / rect.height } : { element, below: rect.top - line };
}

/** Keeps the box's reading place as its width changes, for as long as it stands. */
export function useReadingPlace(box: Readonly<Ref<HTMLElement | null>>): void {
  let observer: ResizeObserver | null = null;
  let scroller: HTMLElement | null = null;
  let place: Place | null = null;
  // The width the place was last put back for, and the offset that putting back left.
  let width = 0;
  let restored: number | null = null;

  function remember(): void {
    // A scroll the new width made itself, before the place is put back, says nothing of the reader.
    if (scroller === null || scroller.clientWidth !== width || scroller.scrollTop === restored) return;

    restored = null;
    place = scroller.scrollTop === 0 ? null : placeIn(scroller);
  }

  function restore(): void {
    if (scroller === null || scroller.clientWidth === 0 || scroller.clientWidth === width) return;

    width = scroller.clientWidth;

    if (place === null || !place.element.isConnected) return;

    const rect = place.element.getBoundingClientRect();
    const offset = "above" in place ? -place.above * rect.height : place.below;

    scroller.scrollTop += rect.top - scroller.getBoundingClientRect().top - offset;
    restored = scroller.scrollTop;
  }

  onMounted(() => {
    scroller = box.value;

    if (scroller === null) return;

    width = scroller.clientWidth;
    scroller.addEventListener("scroll", remember, { passive: true });
    observer = new ResizeObserver(restore);
    observer.observe(scroller);
  });

  onBeforeUnmount(() => {
    observer?.disconnect();
    scroller?.removeEventListener("scroll", remember);
  });
}
