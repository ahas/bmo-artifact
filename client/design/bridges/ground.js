((answer, drawn) => {
  const sheet = document.querySelector("style[data-archive-sheet]");
  const turned = sheet.textContent;
  const answerWith = answer("light");
  const still = new CSSStyleSheet();
  const pen = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const seen = new Map();
  // The relative luminance at which black and white text contrast a ground equally.
  const middle = 0.179;
  let dark = false;
  let wordless = true;
  let settled = false;
  // A page that goes on changing its own styles is not measured for every change without end.
  let changesLeft = 100;

  still.replaceSync("*,*::before,*::after{transition:none!important}");

  // The relative luminance of a colour, none where it is less than half opaque or is no colour.
  const lightness = (colour) => {
    if (!seen.has(colour)) {
      pen.clearRect(0, 0, 1, 1);
      pen.fillStyle = "transparent";
      pen.fillStyle = colour;
      pen.fillRect(0, 0, 1, 1);

      const [red, green, blue, alpha] = pen.getImageData(0, 0, 1, 1).data;
      const linear = (value) => ((value /= 255) <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);

      seen.set(colour, alpha < 128 ? null : 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue));
    }

    return seen.get(colour);
  };

  // Whether more of the page's words stand on a dark ground than on a light one.
  const measured = () => {
    const grounds = new Map();

    // The lightness behind an element, none where a picture or nothing at all is behind it.
    const ground = (element) => {
      if (element === null) return null;

      if (!grounds.has(element)) {
        const style = getComputedStyle(element);
        const pictured = style.backgroundImage !== "none" && style.backgroundClip !== "text";

        grounds.set(element, lightness(style.backgroundColor) ?? (pictured ? null : ground(element.parentElement)));
      }

      return grounds.get(element);
    };

    const onDark = (element) => {
      const behind = ground(element);

      if (behind !== null) return behind < middle;

      const style = getComputedStyle(element);
      const ink = lightness(element instanceof SVGElement ? style.fill : style.color);

      return ink !== null && ink > middle;
    };

    const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    let balance = onDark(document.body) ? 1 : -1;
    let left = 2000;

    wordless = true;

    while (left > 0 && words.nextNode()) {
      const element = words.currentNode.parentElement;
      const length = words.currentNode.data.trim().length;

      if (length === 0 || element.closest("script,style,noscript,template,pre")) continue;

      left -= 1;
      wordless = false;
      balance += onDark(element) ? length : -length;
    }

    return balance > 0;
  };

  const settle = () => {
    if (document.body === null || !sheet.isConnected) return;

    settled = true;
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, still];
    sheet.sheet.disabled = true;

    const found = measured();

    sheet.sheet.disabled = false;

    if (found !== dark) {
      dark = found;
      sheet.textContent = dark ? drawn : turned;
      answerWith(dark ? "dark" : "light");

      if (dark) document.documentElement.setAttribute("data-archive-scheme", "dark");
      else document.documentElement.removeAttribute("data-archive-scheme");
    }

    // Styles are flushed while transitions are still off, so none starts from the measured state.
    getComputedStyle(document.body).color;
    document.adoptedStyleSheets = document.adoptedStyleSheets.filter((one) => one !== still);
  };

  const changed = () => {
    if (changesLeft > 0) {
      changesLeft -= 1;
      settle();
    }
  };

  const first = () => (document.body === null ? requestAnimationFrame(first) : settle());

  requestAnimationFrame(first);
  document.addEventListener("DOMContentLoaded", settle);
  addEventListener("load", settle);
  document.addEventListener(
    "load",
    (event) => {
      if (event.target.localName === "link") changed();
    },
    true
  );

  const styling = (node) => node.localName === "style" || node.localName === "link" || node.parentNode?.localName === "style";

  new MutationObserver((changes) => {
    const worth = changes.some((change) => {
      // The sheet and the root's mark are this script's own writing.
      if (change.target === sheet) return false;

      if (change.type === "attributes") {
        const painted = change.target === document.body || change.target === document.documentElement;

        return painted && change.attributeName !== "style" && change.attributeName !== "data-archive-scheme";
      }

      return (wordless && document.body !== null && change.addedNodes.length > 0) || [...change.addedNodes].some(styling);
    });

    if (worth) changed();
  }).observe(document.documentElement, { attributes: true, childList: true, subtree: true });

  const ask = window.matchMedia;

  window.matchMedia = (query) => {
    if (!settled) settle();

    return ask(query);
  };
})
