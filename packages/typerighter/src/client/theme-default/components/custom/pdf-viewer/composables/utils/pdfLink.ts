/**
 * Result of splitting a PDF URL into its clean document URL and optional deep-link target
 */
export interface ParsedPdfLink {
  /** Clean PDF file URL with `page` / `selection` stripped (preserving unrelated query parameters) */
  baseUrl: string;
  /** 1-based target page number, if present and valid */
  page?: number;
  /** Obsidian-compatible text selection coordinates on `page`, if present and valid */
  selection?: PdfSelection;
}

/**
 * Obsidian-compatible text selection coordinates within a single PDF page's `textLayer.textDivs`
 */
export interface PdfSelection {
  /** Index of the starting `textLayer.textDivs` span */
  beginIndex: number;
  /** Character offset within the starting span's text node */
  beginOffset: number;
  /** Index of the ending `textLayer.textDivs` span */
  endIndex: number;
  /** Character offset within the ending span's text node */
  endOffset: number;
}

/**
 * Build an Obsidian-compatible PDF fragment link:
 * - `baseUrl` when `page` is omitted
 * - `baseUrl#page=N` for page-only links
 * - `baseUrl#page=N&selection=beginIndex,beginOffset,endIndex,endOffset` for text selection links
 */
export function buildPdfLink (
  baseUrl: string,
  page?: number,
  selection?: PdfSelection,
): string {
  if (!page) return baseUrl;

  if (selection) {
    const coordinates = `${selection.beginIndex},${selection.beginOffset},${selection.endIndex},${selection.endOffset}`;

    return `${baseUrl}#page=${page}&selection=${coordinates}`;
  }

  return `${baseUrl}#page=${page}`;
}

/**
 * Parse Obsidian-compatible `page` and `selection` parameters from either:
 * - The URL fragment (`#page=2&selection=...`)
 * - Query string (`?page=2&selection=...`)
 * returning a clean `baseUrl` ready to pass to PDF.js `getDocument()`
 */
export function parsePdfLink (rawSrc: string): ParsedPdfLink {
  // 1. Split off the `#fragment` part
  const hashIndex = rawSrc.indexOf('#');
  const hashPart = 0 <= hashIndex ? rawSrc.slice(hashIndex + 1) : '';
  const withoutHash = 0 <= hashIndex ? rawSrc.slice(0, hashIndex) : rawSrc;

  // 2. Split off the `?query` part
  const queryIndex = withoutHash.indexOf('?');
  const queryPart = 0 <= queryIndex ? withoutHash.slice(queryIndex + 1) : '';
  const pathPart =
    0 <= queryIndex ? withoutHash.slice(0, queryIndex) : withoutHash;

  // 3. Read `page` and `selection` (fragment takes precedence over query string)
  const hashParams = new URLSearchParams(hashPart);
  const queryParams = new URLSearchParams(queryPart);

  const page =
    parsePageParameter(hashParams.get('page'))
    ?? parsePageParameter(queryParams.get('page'));
  const selection =
    parseSelectionParameter(hashParams.get('selection'))
    ?? parseSelectionParameter(queryParams.get('selection'));

  // 4. Rebuild `baseUrl` preserving unrelated query params (e.g. signed asset tokens)
  queryParams.delete('page');
  queryParams.delete('selection');
  const remainingQuery = queryParams.toString();
  const baseUrl = remainingQuery ? `${pathPart}?${remainingQuery}` : pathPart;

  return {
    baseUrl,
    page,
    selection,
  };
}

/**
 * Parse a 1-based `page` parameter string into a positive integer, or `undefined` if missing/invalid
 */
function parsePageParameter (raw: string | null): number | undefined {
  if (!raw) return undefined;
  const page = Number.parseInt(raw.trim(), 10);

  return Number.isNaN(page) || page < 1 ? undefined : page;
}

/**
 * Parse a comma-separated `beginIndex,beginOffset,endIndex,endOffset` string into a `PdfSelection`,
 * returning `undefined` if it does not contain exactly four non-negative integers
 */
function parseSelectionParameter (raw: string | null): PdfSelection | undefined {
  if (!raw) return undefined;
  const parts = raw.split(',').map((part) => Number.parseInt(part.trim(), 10));

  if (
    parts.length !== 4
    || parts.some((value) => Number.isNaN(value) || value < 0)
  ) {
    return undefined;
  }

  const [
    beginIndex,
    beginOffset,
    endIndex,
    endOffset,
  ] = parts;

  return {
    beginIndex,
    beginOffset,
    endIndex,
    endOffset,
  };
}
