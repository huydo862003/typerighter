import {
  onMounted,
  ref,
  watch,
  type ShallowRef,
} from 'vue';
import {
  parsePdfLink,
} from '../utils/pdfLink';
import {
  highlightSelectionOnPage,
} from '../utils/pdfSelection';

const PDFJS_VERSION = '6.5.438';
const PDFJS_CDN = `https://cdn.jsdelivr.net/npm/pdfjs-dist@${PDFJS_VERSION}`;
const PDFJS_CSS = `${PDFJS_CDN}/web/pdf_viewer.css`;
const PDFJS_ESM = `${PDFJS_CDN}/+esm`;
const PDFJS_WORKER = `${PDFJS_CDN}/build/pdf.worker.mjs`;

const PAGE_HORIZONTAL_PADDING = 32;
const MIN_PAGE_WIDTH = 300;

let pdfJsPromise: Promise<PdfJsModule> | undefined;

/**
 * Load PDF.js from CDN and render supersampled page canvases + selectable text layers
 * into `containerRef`, scrolling to and highlighting any deep-linked page/selection
 */
export function usePdfRenderer (
  containerRef: Readonly<ShallowRef<HTMLDivElement | null>>,
  getSrc: () => string,
) {
  const errorMessage = ref('');
  const pageTextDivs = new Map<number, HTMLElement[]>();
  let activeRenderId = 0;

  /**
   * Fetch and render all pages of `rawUrl`, aborting cleanly if superseded by a newer `src`
   */
  async function renderPdf (rawUrl: string) {
    const container = containerRef.value;

    if (!container || !rawUrl) return;

    const renderId = ++activeRenderId;
    const parsedLink = parsePdfLink(rawUrl);

    errorMessage.value = '';
    pageTextDivs.clear();

    try {
      // 1. Load PDF.js stylesheet + ESM bundle once, then open the document
      const pdfjs = await loadPdfJs();
      const pdfDocument = await pdfjs.getDocument({
        url: parsedLink.baseUrl,
      }).promise;

      if (renderId !== activeRenderId) return;

      // 2. Compute single-pass 2x supersampled scale to fit the viewer width
      const outputScale = (window.devicePixelRatio || 1) * 2;
      const targetWidth = Math.max(
        container.clientWidth - PAGE_HORIZONTAL_PADDING,
        MIN_PAGE_WIDTH,
      );

      container.innerHTML = '';

      // 3. Render each page sequentially and scroll/highlight the target page if specified
      for (let pageNumber = 1; pageNumber <= pdfDocument.numPages; pageNumber++) {
        if (renderId !== activeRenderId) return;

        const page = await pdfDocument.getPage(pageNumber);
        const {
          pageWrapper,
          textDivs,
        } = await renderPage(
          pdfjs,
          page,
          pageNumber,
          container,
          targetWidth,
          outputScale,
        );

        pageTextDivs.set(pageNumber, textDivs);

        if (parsedLink.page === pageNumber) {
          const highlightTarget = parsedLink.selection
            ? highlightSelectionOnPage(pageWrapper, textDivs, parsedLink.selection)
            : undefined;

          (highlightTarget ?? pageWrapper).scrollIntoView({
            behavior: 'smooth',
            block: highlightTarget ? 'center' : 'start',
          });
        }
      }
    } catch (error) {
      if (renderId !== activeRenderId) return;

      errorMessage.value =
        error instanceof Error ? error.message : 'Failed to load PDF';
    }
  }

  onMounted(() => {
    void renderPdf(getSrc());
  });

  watch(getSrc, (nextSrc) => {
    void renderPdf(nextSrc);
  });

  return {
    errorMessage,
    pageTextDivs,
  };
}

interface PdfDocument {
  numPages: number;
  getPage: (pageNumber: number) => Promise<PdfPage>;
}

interface PdfJsModule {
  GlobalWorkerOptions: {
    workerSrc: string;
  };
  getDocument: (params: {
    url: string;
  }) => {
    promise: Promise<PdfDocument>;
  };
  TextLayer: new (params: {
    textContentSource: unknown;
    container: HTMLElement;
    viewport: PdfViewport;
  }) => {
    textDivs: HTMLElement[];
    render: () => Promise<void>;
  };
}

interface PdfPage {
  getViewport: (params: {
    scale: number;
  }) => PdfViewport;
  render: (params: {
    canvas: HTMLCanvasElement;
    canvasContext: CanvasRenderingContext2D;
    transform?: number[];
    viewport: PdfViewport;
  }) => {
    promise: Promise<void>;
  };
  getTextContent: () => Promise<unknown>;
}

interface PdfViewport {
  width: number;
  height: number;
}

/**
 * Load `pdf_viewer.css` and the PDF.js ESM bundle from jsDelivr once, caching the shared promise
 */
function loadPdfJs (): Promise<PdfJsModule> {
  pdfJsPromise ??= (async () => {
    // 1. Wait for `pdf_viewer.css` before any `TextLayer` measures font styles
    if (!document.querySelector(`link[href="${PDFJS_CSS}"]`)) {
      await new Promise<void>((resolve) => {
        const link = document.createElement('link');

        link.rel = 'stylesheet';
        link.href = PDFJS_CSS;
        link.onload = () => resolve();
        link.onerror = () => resolve();
        document.head.appendChild(link);
      });
    }

    // 2. Import PDF.js and point `GlobalWorkerOptions` at the matching CDN worker
    const pdfjs = (await import(/* @vite-ignore */ PDFJS_ESM)) as PdfJsModule;

    pdfjs.GlobalWorkerOptions.workerSrc = PDFJS_WORKER;

    return pdfjs;
  })();

  return pdfJsPromise;
}

/**
 * Mount a single `.td-pdf-page` element, paint its 2x supersampled canvas, and render its selectable `TextLayer`
 */
async function renderPage (
  pdfjs: PdfJsModule,
  page: PdfPage,
  pageNumber: number,
  container: HTMLElement,
  targetWidth: number,
  outputScale: number,
): Promise<{
  pageWrapper: HTMLElement;
  textDivs: HTMLElement[];
}> {
  // 1. Scale the page viewport to fit `targetWidth`
  const baseViewport = page.getViewport({
    scale: 1,
  });
  const scale = targetWidth / baseViewport.width;
  const viewport = page.getViewport({
    scale,
  });
  const width = Math.floor(viewport.width);
  const height = Math.floor(viewport.height);

  // 2. Create and mount the page DOM before `TextLayer.render()` so `getComputedStyle` works
  const pageWrapper = document.createElement('div');

  pageWrapper.className = 'td-pdf-page';
  pageWrapper.dataset.pageNumber = String(pageNumber);
  pageWrapper.style.width = `${width}px`;
  pageWrapper.style.height = `${height}px`;
  pageWrapper.style.setProperty('--scale-factor', String(scale));

  const canvas = document.createElement('canvas');

  canvas.width = Math.floor(viewport.width * outputScale);
  canvas.height = Math.floor(viewport.height * outputScale);

  const textLayerDiv = document.createElement('div');

  textLayerDiv.className = 'textLayer';

  pageWrapper.append(canvas, textLayerDiv);
  container.appendChild(pageWrapper);

  // 3. Paint the supersampled PDF page onto the canvas
  const context = canvas.getContext('2d');

  if (context) {
    await page.render({
      canvas,
      canvasContext: context,
      transform:
        outputScale === 1
          ? undefined
          : [
            outputScale,
            0,
            0,
            outputScale,
            0,
            0,
          ],
      viewport,
    }).promise;
  }

  // 4. Render selectable text spans over the canvas
  const textLayer = new pdfjs.TextLayer({
    textContentSource: await page.getTextContent(),
    container: textLayerDiv,
    viewport,
  });

  await textLayer.render();

  return {
    pageWrapper,
    textDivs: textLayer.textDivs,
  };
}
