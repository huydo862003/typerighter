import type {
  PdfSelection,
} from './pdfLink';

/**
 * Compute Obsidian-compatible `selection` coordinates (`beginIndex,beginOffset,endIndex,endOffset`)
 * from the active browser DOM selection inside a rendered PDF page's `textLayer.textDivs`.
 * Returns `undefined` when nothing is selected or the selection crosses outside a single PDF page
 */
export function extractSelectionFromPage (
  domSelection: Selection | null,
  pageTextDivs: Map<number, HTMLElement[]>,
):
  | {
    page: number;
    selection: PdfSelection;
  }
  | undefined {
  if (
    !domSelection
    || domSelection.isCollapsed
    || domSelection.rangeCount === 0
  ) {
    return undefined;
  }

  // 1. Find the `.td-pdf-page` containing the selection start
  const range = domSelection.getRangeAt(0);
  const startElement = getContainingElement(range.startContainer);
  const pageWrapper = startElement?.closest<HTMLElement>('.td-pdf-page');

  if (!pageWrapper) return undefined;

  const pageNumber = Number.parseInt(pageWrapper.dataset.pageNumber ?? '', 10);

  if (Number.isNaN(pageNumber)) return undefined;

  // 2. Map start/end containers to indices inside PDF.js `textLayer.textDivs`
  const textDivs = pageTextDivs.get(pageNumber);

  if (!textDivs || textDivs.length === 0) return undefined;

  const beginIndex = findContainingTextDiv(range.startContainer, textDivs);
  const endIndex = findContainingTextDiv(range.endContainer, textDivs);

  if (beginIndex < 0 || endIndex < 0) return undefined;

  // 3. Pair the span indices with the DOM Range character offsets
  return {
    page: pageNumber,
    selection: {
      beginIndex,
      beginOffset: range.startOffset,
      endIndex,
      endOffset: range.endOffset,
    },
  };
}

/**
 * Render highlight overlay boxes on a PDF page for an Obsidian-compatible selection
 * and return the first highlight element so callers can scroll it into view
 */
export function highlightSelectionOnPage (
  pageWrapper: HTMLElement,
  textDivs: HTMLElement[],
  selection: PdfSelection,
): HTMLElement | undefined {
  // 1. Resolve the start and end Text nodes inside `textLayer.textDivs`
  const startDiv = textDivs[selection.beginIndex];
  const endDiv = textDivs[selection.endIndex];

  if (!startDiv || !endDiv) return undefined;

  const startText = resolveTextNode(startDiv);
  const endText = resolveTextNode(endDiv);

  if (!startText || !endText) return undefined;

  // 2. Build a DOM Range clamped to each text node's length
  const range = document.createRange();

  range.setStart(startText, Math.min(selection.beginOffset, startText.length));
  range.setEnd(endText, Math.min(selection.endOffset, endText.length));

  // 3. Convert zoomed viewport rects into unzoomed page-local highlight overlays
  const pageRect = pageWrapper.getBoundingClientRect();
  const currentZoom = pageRect.width / pageWrapper.offsetWidth || 1;
  const rects = Array.from(range.getClientRects());

  if (rects.length === 0) return undefined;

  let firstHighlight: HTMLElement | undefined;

  for (const rect of rects) {
    if (rect.width === 0 || rect.height === 0) continue;

    const highlight = document.createElement('div');

    highlight.className = 'td-pdf-selection-highlight';
    highlight.style.left = `${(rect.left - pageRect.left) / currentZoom}px`;
    highlight.style.top = `${(rect.top - pageRect.top) / currentZoom}px`;
    highlight.style.width = `${rect.width / currentZoom}px`;
    highlight.style.height = `${rect.height / currentZoom}px`;
    pageWrapper.appendChild(highlight);

    if (!firstHighlight) {
      firstHighlight = highlight;
    }
  }

  return firstHighlight;
}

/**
 * Find the index of the PDF.js `textLayer` span (`textDivs[i]`) that owns a DOM `Range` boundary node.
 * Returns `-1` if the node does not belong to any span on that page
 */
function findContainingTextDiv (node: Node, textDivs: HTMLElement[]): number {
  const element = getContainingElement(node);

  if (!element) return -1;

  return textDivs.findIndex(
    (textDiv) => textDiv === element || textDiv.contains(element),
  );
}

/**
 * Return `node` itself when it is already an `HTMLElement`, or its `parentElement`
 * when it is a `Text` (or other non-element) node from a DOM `Range` boundary
 */
function getContainingElement (node: Node): HTMLElement | null {
  return node instanceof HTMLElement ? node : node.parentElement;
}

/**
 * Locate the first descendant `Text` node inside a PDF.js `textLayer` span so `Range.setStart`/`setEnd`
 * can address character offsets directly (fast-pathing `firstChild` before walking deeper wrappers)
 */
function resolveTextNode (element: HTMLElement): Text | undefined {
  if (element.firstChild instanceof Text) {
    return element.firstChild;
  }

  const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  const next = walker.nextNode();

  return next instanceof Text ? next : undefined;
}
