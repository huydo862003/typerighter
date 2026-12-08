import {
  describe, expect, it,
} from 'vitest';
import {
  buildPdfLink, parsePdfLink,
} from './pdfLink';

describe('parsePdfLink', () => {
  it('should parse plain pdf url without params', () => {
    expect(parsePdfLink('/assets/spec.pdf')).toEqual({
      baseUrl: '/assets/spec.pdf',
      page: undefined,
      selection: undefined,
    });
  });

  it('should parse Obsidian-style fragment page and selection', () => {
    expect(parsePdfLink('/assets/spec.pdf#page=3&selection=2,5,4,12')).toEqual({
      baseUrl: '/assets/spec.pdf',
      page: 3,
      selection: {
        beginIndex: 2,
        beginOffset: 5,
        endIndex: 4,
        endOffset: 12,
      },
    });
  });

  it('should parse query string page and selection while preserving other query params', () => {
    expect(
      parsePdfLink('/assets/spec.pdf?token=abc&page=2&selection=0,1,0,9'),
    ).toEqual({
      baseUrl: '/assets/spec.pdf?token=abc',
      page: 2,
      selection: {
        beginIndex: 0,
        beginOffset: 1,
        endIndex: 0,
        endOffset: 9,
      },
    });
  });

  it('should ignore invalid page and selection parameters', () => {
    expect(parsePdfLink('/assets/spec.pdf#page=0&selection=1,2,foo')).toEqual({
      baseUrl: '/assets/spec.pdf',
      page: undefined,
      selection: undefined,
    });
  });
});

describe('buildPdfLink', () => {
  it('should build page-only fragment link', () => {
    expect(buildPdfLink('/assets/spec.pdf', 4)).toBe('/assets/spec.pdf#page=4');
  });

  it('should build Obsidian-compatible selection fragment link', () => {
    expect(
      buildPdfLink('/assets/spec.pdf', 1, {
        beginIndex: 0,
        beginOffset: 13,
        endIndex: 0,
        endOffset: 17,
      }),
    ).toBe('/assets/spec.pdf#page=1&selection=0,13,0,17');
  });

  it('should return base url without fragment when page is omitted', () => {
    expect(buildPdfLink('/assets/spec.pdf')).toBe('/assets/spec.pdf');
  });
});
