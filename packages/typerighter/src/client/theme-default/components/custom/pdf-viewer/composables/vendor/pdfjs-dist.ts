const PDFJS_VERSION = '6.5.438';
const PDFJS_CDN = `https://cdn.jsdelivr.net/npm/pdfjs-dist@${PDFJS_VERSION}`;
const PDFJS_CSS = `${PDFJS_CDN}/web/pdf_viewer.css`;
const PDFJS_ESM = `${PDFJS_CDN}/+esm`;
const PDFJS_WORKER = `${PDFJS_CDN}/build/pdf.worker.mjs`;

let pdfJsPromise: Promise<PdfJsModule> | undefined;

export interface PdfDocument {
  numPages: number;
  getPage: (pageNumber: number) => Promise<PdfPage>;
}

export interface PdfJsModule {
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

export interface PdfPage {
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

export interface PdfViewport {
  width: number;
  height: number;
}

/**
 * Initialize `pdf_viewer.css` and dynamically import the PDF.js ESM bundle from jsDelivr once,
 * caching the shared promise across viewer instances
 */
export function loadPdfJs (): Promise<PdfJsModule> {
  pdfJsPromise ??= (async () => {
    // 1. Ensure `pdf_viewer.css` is loaded before any `TextLayer` measures font styles
    await initializePdfJsStylesheet();

    // 2. Import PDF.js and point `GlobalWorkerOptions` at the matching CDN worker
    const pdfjs = (await import(/* @vite-ignore */ PDFJS_ESM)) as PdfJsModule;

    pdfjs.GlobalWorkerOptions.workerSrc = PDFJS_WORKER;

    return pdfjs;
  })();

  return pdfJsPromise;
}

/**
 * Inject the PDF.js viewer stylesheet into `<head>` if not already present and wait for it to load
 */
async function initializePdfJsStylesheet (): Promise<void> {
  if (document.querySelector(`link[href="${PDFJS_CSS}"]`)) {
    return;
  }

  await new Promise<void>((resolve) => {
    const link = document.createElement('link');

    link.rel = 'stylesheet';
    link.href = PDFJS_CSS;
    link.onload = () => resolve();
    link.onerror = () => resolve();
    document.head.appendChild(link);
  });
}
