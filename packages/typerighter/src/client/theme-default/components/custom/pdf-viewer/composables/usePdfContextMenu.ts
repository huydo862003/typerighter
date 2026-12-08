import type {
  MaybeRefOrGetter,
} from 'vue';
import {
  onMounted, onUnmounted, ref, toValue,
} from 'vue';
import {
  type PdfSelection, buildPdfLink, parsePdfLink,
} from './utils/pdfLink';
import {
  extractSelectionFromPage,
} from './utils/pdfSelection';

const TOAST_DURATION_MS = 1500;

export interface PdfContextMenuState {
  visible: boolean;
  x: number;
  y: number;
  pageNumber?: number;
  selection?: PdfSelection;
}

/**
 * Manage right-click context menu state and clipboard actions (selection link, page link)
 */
export function usePdfContextMenu (
  src: MaybeRefOrGetter<string>,
  pageTextDivs: Map<number, HTMLElement[]>,
) {
  const contextMenu = ref<PdfContextMenuState>({
    visible: false,
    x: 0,
    y: 0,
  });
  const copiedMessage = ref('');

  /**
   * Dismiss the context menu if it is currently open
   */
  function closeContextMenu () {
    if (contextMenu.value.visible) {
      contextMenu.value.visible = false;
    }
  }

  /**
   * Capture active PDF text selection (or the clicked page) and open the menu at the pointer position
   */
  function openContextMenu (event: MouseEvent) {
    // 1. Extract selection coordinates if text is currently highlighted inside a PDF page
    const extracted = extractSelectionFromPage(
      window.getSelection(),
      pageTextDivs,
    );

    // 2. Fall back to the right-clicked `.td-pdf-page` number when no text is selected
    const targetElement =
      event.target instanceof HTMLElement ? event.target : null;
    const pageWrapper = targetElement?.closest<HTMLElement>('.td-pdf-page');
    const clickedPage = Number.parseInt(
      pageWrapper?.dataset.pageNumber ?? '',
      10,
    );

    contextMenu.value = {
      visible: true,
      x: event.clientX,
      y: event.clientY,
      pageNumber:
        extracted?.page
        ?? (Number.isNaN(clickedPage) ? undefined : clickedPage),
      selection: extracted?.selection,
    };
  }

  /**
   * Copy an Obsidian-compatible `#page=N&selection=...` deep link for the selected text
   */
  function copySelectionLink () {
    const {
      pageNumber, selection,
    } = contextMenu.value;

    if (!pageNumber || !selection) return;

    void copyToClipboard(
      buildPdfLink(getBaseUrl(), pageNumber, selection),
      'Selection link copied',
    );
  }

  /**
   * Copy a `#page=N` deep link for the target page (or the base PDF URL if outside any page)
   */
  function copyPageLink () {
    const {
      pageNumber,
    } = contextMenu.value;

    void copyToClipboard(
      buildPdfLink(getBaseUrl(), pageNumber),
      pageNumber ? `Page ${pageNumber} link copied` : 'Link copied',
    );
  }

  /**
   * Return the clean PDF URL stripped of any existing `page` / `selection` parameters
   */
  function getBaseUrl (): string {
    return parsePdfLink(toValue(src)).baseUrl;
  }

  /**
   * Write `text` to the system clipboard, close the menu, and show a brief confirmation toast
   */
  async function copyToClipboard (text: string, feedback: string) {
    closeContextMenu();
    try {
      await navigator.clipboard.writeText(text);
      copiedMessage.value = feedback;
      setTimeout(() => {
        copiedMessage.value = '';
      }, TOAST_DURATION_MS);
    } catch {
      // Clipboard API may fail in insecure contexts
    }
  }

  onMounted(() => {
    window.addEventListener('click', closeContextMenu);
  });

  onUnmounted(() => {
    window.removeEventListener('click', closeContextMenu);
  });

  return {
    contextMenu,
    copiedMessage,
    openContextMenu,
    closeContextMenu,
    copySelectionLink,
    copyPageLink,
  };
}
